//! # Interpreter
//!
//! The interpreter walks the AST and executes it. It holds the current scope,
//! the global scope (where built-ins live), a small pseudo-random number
//! generator for `rand`, and (with `feature = "game"`) the 2D game context.

use std::cell::RefCell;
use std::rc::Rc;

use std::io::Write;

use crate::ast::{BinaryOp, Expr, Stmt, UnaryOp};
use crate::error::{BeCodeError, Span};
use crate::value::{Env, Value};

#[cfg(feature = "game")]
use crate::game::GameContext;

/// Control flow within a block of statements.
#[derive(Clone)]
enum Flow { Continue, Return(Value) }

pub struct Interpreter {
    /// The top-level scope: built-ins and user-defined globals live here.
    pub globals: Rc<RefCell<Env>>,
    /// The scope currently being executed.
    pub env: Rc<RefCell<Env>>,
    /// Pseudo-random seed used by `rand()` / `rand_range()`.
    rng: u64,
    /// `true` once `window(...)` has been called (game mode).
    pub game_mode: bool,
    /// The 2D game context (textures, sounds, and pending asset loads).
    #[cfg(feature = "game")]
    pub game_ctx: Option<Rc<RefCell<GameContext>>>,
    /// The span most recently being executed (used as a fallback location in
    /// error messages).
    pub current_span: Span,
}

impl Interpreter {
    pub fn new() -> Self {
        let globals = Rc::new(RefCell::new(Env::new()));
        let env = Rc::clone(&globals);
        Self {
            globals,
            env,
            rng: 0x1234_5678_9abc_def0,
            game_mode: false,
            #[cfg(feature = "game")]
            game_ctx: None,
            current_span: Span::new(1, 1),
        }
    }

    /// Define a global variable (used to register built-ins).
    pub fn define(&mut self, name: &str, value: Value) {
        self.globals.borrow_mut().define(name.to_string(), value);
    }

    /// Read and run a source file.
    pub fn run_file(&mut self, path: &str) -> Result<(), BeCodeError> {
        let source = std::fs::read_to_string(path)
            .map_err(|e| BeCodeError::io(format!("could not read '{}': {}", path, e)))?;
        let tokens = crate::lexer::Lexer::new(&source).tokenize()?;
        let mut parser = crate::parser::Parser::new(&tokens);
        let stmts = parser.parse()?;
        self.exec_block(&stmts)?;
        Ok(())
    }

    /// Execute a list of statements, returning early if a `return` is hit.
    fn exec_block(&mut self, stmts: &[Stmt]) -> Result<Flow, BeCodeError> {
        for stmt in stmts {
            match self.exec_stmt(stmt)? {
                Flow::Continue => {}
                f @ Flow::Return(_) => return Ok(f),
            }
        }
        Ok(Flow::Continue)
    }

    fn exec_stmt(&mut self, stmt: &Stmt) -> Result<Flow, BeCodeError> {
        match stmt {
            Stmt::Print { values } => {
                let out: Vec<String> = values.iter().map(|v| {
                    self.eval_expr(v).map(|v| v.to_string())
                }).collect::<Result<Vec<_>, _>>()?;
                println!("{}", out.join(" "));
                Ok(Flow::Continue)
            }
            Stmt::Input { prompt } => {
                if let Some(p) = prompt {
                    let prompt_str = self.eval_expr(p)?.as_str(self.current_span)?;
                    print!("{}", prompt_str);
                    std::io::stdout().flush().map_err(|e| {
                        BeCodeError::io(format!("could not write prompt: {}", e))
                    })?;
                }
                let mut line = String::new();
                std::io::stdin()
                    .read_line(&mut line)
                    .map_err(|e| BeCodeError::io(format!("could not read input: {}", e)))?;
                let _ = line.trim_end_matches(&['\n', '\r'][..]);
                // Input as a statement: discard the result (or assign via `name is input ...`)
                // Actually `input` as a statement reads and discards.
                // For assignment, `name is input ...` is handled by Assign + Call.
                Ok(Flow::Continue)
            }
            Stmt::Assign { name, value } => {
                let v = self.eval_expr(value)?;
                self.env.borrow_mut().define(name.clone(), v);
                Ok(Flow::Continue)
            }
            Stmt::If { condition, then_branch, else_branch } => {
                if self.eval_expr(condition)?.is_truthy() {
                    self.exec_block(then_branch)
                } else {
                    self.exec_block(else_branch)
                }
            }
            Stmt::For { var, from, to, step, body } => {
                let mut i = self.eval_expr(from)?.as_num(self.current_span)?;
                let end = self.eval_expr(to)?.as_num(self.current_span)?;
                let step = match step {
                    Some(s) => self.eval_expr(s)?.as_num(self.current_span)?,
                    None => 1.0,
                };
                let mut count = 0u64;
                let max_iterations = 10_000_000;
                let forward = step > 0.0;
                while if forward { i <= end } else { i >= end } {
                    count += 1;
                    if count > max_iterations {
                        return Err(BeCodeError::runtime(
                            "for loop ran too many iterations (possible infinite loop)",
                            self.current_span,
                        ));
                    }
                    self.env.borrow_mut().define(var.clone(), Value::Num(i));
                    match self.exec_block(body)? {
                        Flow::Continue => {}
                        f @ Flow::Return(_) => return Ok(f),
                    }
                    i += step;
                }
                Ok(Flow::Continue)
            }
            Stmt::While { condition, body } => {
                let mut count = 0u64;
                let max_iterations = 10_000_000;
                while self.eval_expr(condition)?.is_truthy() {
                    count += 1;
                    if count > max_iterations {
                        return Err(BeCodeError::runtime(
                            "while loop ran too many iterations (possible infinite loop)",
                            self.current_span,
                        ));
                    }
                    match self.exec_block(body)? {
                        Flow::Continue => {}
                        f @ Flow::Return(_) => return Ok(f),
                    }
                }
                Ok(Flow::Continue)
            }
            Stmt::Func { name, params, body } => {
                let value = Value::Function {
                    params: params.clone(),
                    body: Rc::new(body.clone()),
                    closure: Rc::clone(&self.env),
                };
                self.env.borrow_mut().define(name.clone(), value);
                Ok(Flow::Continue)
            }
            Stmt::Return(expr) => {
                let v = match expr {
                    Some(e) => self.eval_expr(e)?,
                    None => Value::Null,
                };
                Ok(Flow::Return(v))
            }
            Stmt::Expr(expr) => {
                self.eval_expr(expr)?;
                Ok(Flow::Continue)
            }
        }
    }

    /// Evaluate an expression to a value.
    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, BeCodeError> {
        match expr {
            Expr::Num(n) => Ok(Value::Num(*n)),
            Expr::Str(s) => Ok(Value::Str(s.clone())),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Null => Ok(Value::Null),
            Expr::Var(name) => {
                self.env.borrow().get(name).ok_or_else(|| {
                    BeCodeError::runtime(
                        format!("unknown variable '{}'", name),
                        self.current_span,
                    )
                })
            }
            Expr::List(items) => {
                let mut values = Vec::with_capacity(items.len());
                for item in items {
                    values.push(self.eval_expr(item)?);
                }
                Ok(Value::List(values))
            }
            Expr::Binary { left, op, right } => {
                let l = self.eval_expr(left)?;
                let r = self.eval_expr(right)?;
                self.apply_binary(op, l, r)
            }
            Expr::Unary { op, expr } => {
                let v = self.eval_expr(expr)?;
                self.apply_unary(op, v)
            }
            Expr::Call { callee, args } => {
                let mut arg_values = Vec::with_capacity(args.len());
                for arg in args {
                    arg_values.push(self.eval_expr(arg)?);
                }
                let callee_value = self.eval_expr(callee)?;
                self.invoke(callee_value, &arg_values)
            }
        }
    }

    /// Call a callable value with the given arguments.
    pub fn invoke(
        &mut self,
        value: Value,
        args: &[Value],
    ) -> Result<Value, BeCodeError> {
        match value {
            Value::Function { params, body, closure } => {
                self.call_function(&params, &body, &closure, args)
            }
            Value::Builtin { name, func } => {
                func(self, args).map_err(|e| match e {
                    BeCodeError::Runtime { span, .. } if span.line == 0 => {
                        BeCodeError::runtime(
                            format!("builtin '{}' failed: {}", name, e.to_string()),
                            self.current_span,
                        )
                    }
                    _ => e,
                })
            }
            other => Err(BeCodeError::runtime(
                format!("'{}' is not a function", other.type_name()),
                self.current_span,
            )),
        }
    }

    /// Call a global function by name (used by the game loop for callbacks).
    pub fn call_global(
        &mut self,
        name: &str,
        args: Vec<Value>,
    ) -> Result<Value, BeCodeError> {
        let value = self.globals.borrow().get(name).ok_or_else(|| {
            BeCodeError::runtime(
                format!("global '{}' is not defined", name),
                self.current_span,
            )
        })?;
        self.invoke(value, &args)
    }

    fn call_function(
        &mut self,
        params: &[String],
        body: &Rc<Vec<Stmt>>,
        closure: &Rc<RefCell<Env>>,
        args: &[Value],
    ) -> Result<Value, BeCodeError> {
        if args.len() != params.len() {
            return Err(BeCodeError::runtime(
                format!("function expects {} arguments, got {}", params.len(), args.len()),
                self.current_span,
            ));
        }
        let child = Rc::new(RefCell::new(Env::with_parent(Rc::clone(closure))));
        for (p, v) in params.iter().zip(args.iter()) {
            child.borrow_mut().define(p.clone(), v.clone());
        }
        let old_env = Rc::clone(&self.env);
        self.env = child;
        let result = self.exec_block(body);
        self.env = old_env;
        match result? {
            Flow::Continue => Ok(Value::Null),
            Flow::Return(v) => Ok(v),
        }
    }

    fn apply_binary(&mut self, op: &BinaryOp, l: Value, r: Value) -> Result<Value, BeCodeError> {
        use BinaryOp::*;
        match op {
            Plus => match (&l, &r) {
                (Value::Num(a), Value::Num(b)) => Ok(Value::Num(a + b)),
                (Value::Str(a), Value::Str(b)) => Ok(Value::Str(format!("{}{}", a, b))),
                (Value::Str(a), Value::Num(b)) => Ok(Value::Str(format!("{}{}", a, b))),
                (Value::Num(a), Value::Str(b)) => Ok(Value::Str(format!("{}{}", a, b))),
                _ => Err(BeCodeError::runtime("cannot add these types", self.current_span)),
            },
            Minus => self.num_binop(l, r, |a, b| Value::Num(a - b)),
            Star => self.num_binop(l, r, |a, b| Value::Num(a * b)),
            Slash => {
                let a = l.as_num(self.current_span)?;
                let b = r.as_num(self.current_span)?;
                if b == 0.0 {
                    Err(BeCodeError::runtime("division by zero", self.current_span))
                } else {
                    Ok(Value::Num(a / b))
                }
            }
            Percent => {
                let a = l.as_num(self.current_span)?;
                let b = r.as_num(self.current_span)?;
                if b == 0.0 {
                    Err(BeCodeError::runtime("modulo by zero", self.current_span))
                } else {
                    Ok(Value::Num(a % b))
                }
            }
            StarStar => {
                let a = l.as_num(self.current_span)?;
                let b = r.as_num(self.current_span)?;
                Ok(Value::Num(a.powf(b)))
            }
            Eq => Ok(Value::Bool(l == r)),
            Neq => Ok(Value::Bool(l != r)),
            Lt => self.compare(l, r, |a, b| Value::Bool(a < b)),
            Gt => self.compare(l, r, |a, b| Value::Bool(a > b)),
            Le => self.compare(l, r, |a, b| Value::Bool(a <= b)),
            Ge => self.compare(l, r, |a, b| Value::Bool(a >= b)),
            And => Ok(Value::Bool(l.is_truthy() && r.is_truthy())),
            Or => Ok(Value::Bool(l.is_truthy() || r.is_truthy())),
        }
    }

    fn num_binop<F>(&self, l: Value, r: Value, f: F) -> Result<Value, BeCodeError>
    where F: Fn(f64, f64) -> Value {
        let a = l.as_num(self.current_span)?;
        let b = r.as_num(self.current_span)?;
        Ok(f(a, b))
    }

    fn compare<F>(&self, l: Value, r: Value, f: F) -> Result<Value, BeCodeError>
    where F: Fn(f64, f64) -> Value {
        let a = l.as_num(self.current_span)?;
        let b = r.as_num(self.current_span)?;
        Ok(f(a, b))
    }

    fn apply_unary(&mut self, op: &UnaryOp, v: Value) -> Result<Value, BeCodeError> {
        use UnaryOp::*;
        match op {
            Minus => {
                let n = v.as_num(self.current_span)?;
                Ok(Value::Num(-n))
            }
            Not => Ok(Value::Bool(!v.is_truthy())),
        }
    }

    /// Advance the pseudo-random generator and return a value in [0, 1).
    pub fn next_rng(&mut self) -> f64 {
        self.rng = self.rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x = (self.rng >> 11) as f64 / (1u64 << 53) as f64;
        x.clamp(0.0, 1.0)
    }
}
