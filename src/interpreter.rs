//! # Interpreter
//!
//! The interpreter walks the AST and executes it. It holds the current scope,
//! the global scope (where built-ins live), a small pseudo-random number
//! generator for `rand`, and (with `feature = "game"`) the 2D game context.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

use crate::ast::{BinaryOp, Expr, ExprKind, Stmt, StmtKind, UnaryOp};
use crate::error::{BeCodeError, Span};
use crate::value::{Env, Value};

#[cfg(feature = "game")]
use crate::game::GameContext;

/// Upper bound on nested function calls, so a runaway recursion reports a
/// friendly error instead of crashing the process. Kept low enough that the
/// interpreter itself cannot exhaust the native stack first.
const MAX_CALL_DEPTH: usize = 1000;
/// Upper bound on loop iterations, so an accidental infinite loop does not
/// freeze the machine forever.
const MAX_LOOP_ITERATIONS: u64 = 10_000_000;

/// Control flow within a block of statements.
#[derive(Clone)]
enum Flow {
    Normal,
    Return(Value),
    Break,
    Continue,
}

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
    /// How many function calls are currently on the stack.
    call_depth: usize,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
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
            call_depth: 0,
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
        self.run_source(&source)
    }

    /// Run BeCode source text.
    pub fn run_source(&mut self, source: &str) -> Result<(), BeCodeError> {
        // Add the offending source line to every error before returning it.
        self.run_source_inner(source)
            .map_err(|e| e.with_source(source))
    }

    fn run_source_inner(&mut self, source: &str) -> Result<(), BeCodeError> {
        let tokens = crate::lexer::Lexer::new(source).tokenize()?;
        let mut parser = crate::parser::Parser::new(&tokens);
        let stmts = parser.parse()?;
        match self.exec_block(&stmts)? {
            Flow::Normal => Ok(()),
            Flow::Return(_) => Err(BeCodeError::runtime(
                "'return' can only be used inside a function",
                self.current_span,
            )),
            Flow::Break => Err(BeCodeError::runtime(
                "'break' can only be used inside a loop",
                self.current_span,
            )),
            Flow::Continue => Err(BeCodeError::runtime(
                "'continue' can only be used inside a loop",
                self.current_span,
            )),
        }
    }

    /// Execute a list of statements, returning early if control flow leaves.
    fn exec_block(&mut self, stmts: &[Stmt]) -> Result<Flow, BeCodeError> {
        for stmt in stmts {
            match self.exec_stmt(stmt)? {
                Flow::Normal => {}
                other => return Ok(other),
            }
        }
        Ok(Flow::Normal)
    }

    fn exec_stmt(&mut self, stmt: &Stmt) -> Result<Flow, BeCodeError> {
        self.current_span = stmt.span;
        match &stmt.kind {
            StmtKind::Print { values } => {
                let out: Vec<String> = values
                    .iter()
                    .map(|v| self.eval_expr(v).map(|v| v.to_string()))
                    .collect::<Result<Vec<_>, _>>()?;
                println!("{}", out.join(" "));
                Ok(Flow::Normal)
            }
            StmtKind::Assign { name, value } => {
                let v = self.eval_expr(value)?;
                // Update an existing variable (even one from an outer scope,
                // so closures work); create it if this is the first time.
                if !self.env.borrow_mut().assign(name, v.clone()) {
                    self.env.borrow_mut().define(name.clone(), v);
                }
                Ok(Flow::Normal)
            }
            StmtKind::IndexAssign { target, value } => {
                let val = self.eval_expr(value)?;
                self.assign_to_expr(target, val)?;
                Ok(Flow::Normal)
            }
            StmtKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                if self.eval_expr(condition)?.is_truthy() {
                    self.exec_block(then_branch)
                } else {
                    self.exec_block(else_branch)
                }
            }
            StmtKind::For {
                var,
                from,
                to,
                step,
                body,
            } => {
                let mut i = self.eval_expr(from)?.as_num(self.current_span)?;
                let end = self.eval_expr(to)?.as_num(self.current_span)?;
                let step = match step {
                    Some(s) => self.eval_expr(s)?.as_num(self.current_span)?,
                    None => 1.0,
                };
                if step == 0.0 {
                    return Err(BeCodeError::runtime(
                        "the step of a for loop cannot be zero",
                        stmt.span,
                    ));
                }
                let forward = step > 0.0;
                let mut count = 0u64;
                while if forward { i <= end } else { i >= end } {
                    count += 1;
                    if count > MAX_LOOP_ITERATIONS {
                        return Err(BeCodeError::runtime(
                            "for loop ran too many iterations (possible infinite loop)",
                            stmt.span,
                        ));
                    }
                    self.env.borrow_mut().define(var.clone(), Value::Num(i));
                    match self.exec_block(body)? {
                        Flow::Normal => i += step,
                        Flow::Break => break,
                        Flow::Continue => i += step,
                        f @ Flow::Return(_) => return Ok(f),
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::ForEach {
                var,
                iterable,
                body,
            } => {
                let items = match self.eval_expr(iterable)? {
                    Value::List(items) => items,
                    Value::Str(s) => s.chars().map(|c| Value::Str(c.to_string())).collect(),
                    other => {
                        return Err(BeCodeError::runtime(
                            format!(
                                "'for ... in' expects a list or text, got {}",
                                other.type_name()
                            ),
                            stmt.span,
                        ))
                    }
                };
                for item in items {
                    self.env.borrow_mut().define(var.clone(), item);
                    match self.exec_block(body)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        f @ Flow::Return(_) => return Ok(f),
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::While { condition, body } => {
                let mut count = 0u64;
                while self.eval_expr(condition)?.is_truthy() {
                    count += 1;
                    if count > MAX_LOOP_ITERATIONS {
                        return Err(BeCodeError::runtime(
                            "while loop ran too many iterations (possible infinite loop)",
                            stmt.span,
                        ));
                    }
                    match self.exec_block(body)? {
                        Flow::Normal | Flow::Continue => {}
                        Flow::Break => break,
                        f @ Flow::Return(_) => return Ok(f),
                    }
                }
                Ok(Flow::Normal)
            }
            StmtKind::Func { name, params, body } => {
                let value = Value::Function {
                    params: params.clone(),
                    body: Rc::new(body.clone()),
                    closure: Rc::clone(&self.env),
                };
                self.env.borrow_mut().define(name.clone(), value);
                Ok(Flow::Normal)
            }
            StmtKind::Return(expr) => {
                let v = match expr {
                    Some(e) => self.eval_expr(e)?,
                    None => Value::Null,
                };
                Ok(Flow::Return(v))
            }
            StmtKind::Break => Ok(Flow::Break),
            StmtKind::Continue => Ok(Flow::Continue),
            StmtKind::Expr(expr) => {
                self.eval_expr(expr)?;
                Ok(Flow::Normal)
            }
        }
    }

    /// Evaluate an expression to a value.
    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, BeCodeError> {
        self.current_span = expr.span;
        match &expr.kind {
            ExprKind::Num(n) => Ok(Value::Num(*n)),
            ExprKind::Str(s) => Ok(Value::Str(s.clone())),
            ExprKind::Bool(b) => Ok(Value::Bool(*b)),
            ExprKind::Null => Ok(Value::Null),
            ExprKind::Var(name) => self.env.borrow().get(name).ok_or_else(|| {
                BeCodeError::runtime(format!("unknown variable '{}'", name), expr.span)
            }),
            ExprKind::List(items) => {
                let mut values = Vec::with_capacity(items.len());
                for item in items {
                    values.push(self.eval_expr(item)?);
                }
                Ok(Value::List(values))
            }
            ExprKind::Binary { left, op, right } => {
                // `and` / `or` short-circuit: the right side only runs when
                // it can change the result.
                match op {
                    BinaryOp::And => {
                        let l = self.eval_expr(left)?;
                        if !l.is_truthy() {
                            return Ok(Value::Bool(false));
                        }
                        let r = self.eval_expr(right)?;
                        return Ok(Value::Bool(r.is_truthy()));
                    }
                    BinaryOp::Or => {
                        let l = self.eval_expr(left)?;
                        if l.is_truthy() {
                            return Ok(Value::Bool(true));
                        }
                        let r = self.eval_expr(right)?;
                        return Ok(Value::Bool(r.is_truthy()));
                    }
                    _ => {}
                }
                let l = self.eval_expr(left)?;
                let r = self.eval_expr(right)?;
                self.apply_binary(op, l, r)
            }
            ExprKind::Unary { op, expr } => {
                let v = self.eval_expr(expr)?;
                self.apply_unary(op, v)
            }
            ExprKind::Call { callee, args } => {
                let mut arg_values = Vec::with_capacity(args.len());
                for arg in args {
                    arg_values.push(self.eval_expr(arg)?);
                }
                let callee_value = self.eval_expr(callee)?;
                self.invoke(callee_value, &arg_values)
            }
            ExprKind::Index { target, index } => {
                let container = self.eval_expr(target)?;
                let idx = self.eval_expr(index)?;
                get_index(&container, &idx, expr.span)
            }
        }
    }

    /// Call a callable value with the given arguments.
    pub fn invoke(&mut self, value: Value, args: &[Value]) -> Result<Value, BeCodeError> {
        match value {
            Value::Function {
                params,
                body,
                closure,
            } => self.call_function(&params, &body, &closure, args),
            Value::Builtin { name, func } => func(self, args).map_err(|e| match e {
                BeCodeError::Runtime { span, .. } if span.line == 0 => BeCodeError::runtime(
                    format!("builtin '{}' failed: {}", name, e),
                    self.current_span,
                ),
                _ => e,
            }),
            other => Err(BeCodeError::runtime(
                format!("'{}' is not a function", other.type_name()),
                self.current_span,
            )),
        }
    }

    /// Call a global function by name (used by the game loop for callbacks).
    pub fn call_global(&mut self, name: &str, args: Vec<Value>) -> Result<Value, BeCodeError> {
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
                format!(
                    "function expects {} arguments, got {}",
                    params.len(),
                    args.len()
                ),
                self.current_span,
            ));
        }
        if self.call_depth >= MAX_CALL_DEPTH {
            return Err(BeCodeError::runtime(
                "too much recursion: a function called itself too many times",
                self.current_span,
            ));
        }
        let child = Rc::new(RefCell::new(Env::with_parent(Rc::clone(closure))));
        for (p, v) in params.iter().zip(args.iter()) {
            child.borrow_mut().define(p.clone(), v.clone());
        }
        let old_env = Rc::clone(&self.env);
        self.env = child;
        self.call_depth += 1;
        let result = self.exec_block(body);
        self.call_depth -= 1;
        self.env = old_env;
        match result? {
            Flow::Normal => Ok(Value::Null),
            Flow::Return(v) => Ok(v),
            Flow::Break => Err(BeCodeError::runtime(
                "'break' can only be used inside a loop",
                self.current_span,
            )),
            Flow::Continue => Err(BeCodeError::runtime(
                "'continue' can only be used inside a loop",
                self.current_span,
            )),
        }
    }

    fn apply_binary(&mut self, op: &BinaryOp, l: Value, r: Value) -> Result<Value, BeCodeError> {
        use BinaryOp::*;
        match op {
            Plus => match (&l, &r) {
                (Value::Num(a), Value::Num(b)) => Ok(Value::Num(a + b)),
                (Value::List(a), Value::List(b)) => {
                    let mut items = a.clone();
                    items.extend(b.iter().cloned());
                    Ok(Value::List(items))
                }
                // Joining text with any value is allowed, so
                // "count: " + n works without calling str().
                (Value::Str(_), _) | (_, Value::Str(_)) => Ok(Value::Str(format!("{}{}", l, r))),
                _ => Err(BeCodeError::runtime(
                    format!("cannot add {} and {}", l.type_name(), r.type_name()),
                    self.current_span,
                )),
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
            Lt => Ok(Value::Bool(self.compare_values(&l, &r)? == Ordering::Less)),
            Gt => Ok(Value::Bool(
                self.compare_values(&l, &r)? == Ordering::Greater,
            )),
            Le => Ok(Value::Bool(
                self.compare_values(&l, &r)? != Ordering::Greater,
            )),
            Ge => Ok(Value::Bool(self.compare_values(&l, &r)? != Ordering::Less)),
            And | Or => unreachable!("and/or are handled with short-circuiting"),
        }
    }

    fn compare_values(&self, l: &Value, r: &Value) -> Result<Ordering, BeCodeError> {
        match (l, r) {
            (Value::Num(a), Value::Num(b)) => Ok(a.partial_cmp(b).unwrap_or(Ordering::Equal)),
            (Value::Str(a), Value::Str(b)) => Ok(a.cmp(b)),
            _ => Err(BeCodeError::runtime(
                format!("cannot compare {} with {}", l.type_name(), r.type_name()),
                self.current_span,
            )),
        }
    }

    fn num_binop<F>(&self, l: Value, r: Value, f: F) -> Result<Value, BeCodeError>
    where
        F: Fn(f64, f64) -> Value,
    {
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

    /// Assign `value` to an assignable expression: a variable, or an indexed
    /// expression such as `items[0]` or `grid[0][1]`.
    fn assign_to_expr(&mut self, target: &Expr, value: Value) -> Result<(), BeCodeError> {
        match &target.kind {
            ExprKind::Var(name) => {
                if !self.env.borrow_mut().assign(name, value.clone()) {
                    self.env.borrow_mut().define(name.clone(), value);
                }
                Ok(())
            }
            ExprKind::Index {
                target: base,
                index,
            } => {
                let idx = self.eval_expr(index)?;
                let mut container = self.eval_expr(base)?;
                set_in(&mut container, &idx, value, target.span)?;
                self.assign_to_expr(base, container)
            }
            _ => Err(BeCodeError::runtime(
                "this expression cannot be assigned to",
                target.span,
            )),
        }
    }

    /// Advance the pseudo-random generator and return a value in [0, 1).
    pub fn next_rng(&mut self) -> f64 {
        self.rng = self
            .rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let x = (self.rng >> 11) as f64 / (1u64 << 53) as f64;
        x.clamp(0.0, 1.0)
    }
}

/// Turn a (possibly negative) index into a real position in a sequence of
/// length `len`, with beginner-friendly error messages.
fn index_parts(index: &Value, len: usize, span: Span) -> Result<usize, BeCodeError> {
    let n = match index {
        Value::Num(n) => *n,
        other => {
            return Err(BeCodeError::runtime(
                format!("index must be a number, got {}", other.type_name()),
                span,
            ))
        }
    };
    if !n.is_finite() || n.fract() != 0.0 {
        return Err(BeCodeError::runtime("index must be a whole number", span));
    }
    let mut i = n as i64;
    if i < 0 {
        i += len as i64;
    }
    if i < 0 || i as usize >= len {
        return Err(BeCodeError::runtime(
            format!("index {} is out of range (length is {})", n, len),
            span,
        ));
    }
    Ok(i as usize)
}

/// Read `container[index]`.
fn get_index(container: &Value, index: &Value, span: Span) -> Result<Value, BeCodeError> {
    match container {
        Value::List(items) => {
            let i = index_parts(index, items.len(), span)?;
            Ok(items[i].clone())
        }
        Value::Str(s) => {
            let chars: Vec<char> = s.chars().collect();
            let i = index_parts(index, chars.len(), span)?;
            Ok(Value::Str(chars[i].to_string()))
        }
        other => Err(BeCodeError::runtime(
            format!("cannot index into {}", other.type_name()),
            span,
        )),
    }
}

/// Write `value` into `container[index]`.
fn set_in(
    container: &mut Value,
    index: &Value,
    value: Value,
    span: Span,
) -> Result<(), BeCodeError> {
    match container {
        Value::List(items) => {
            let i = index_parts(index, items.len(), span)?;
            items[i] = value;
            Ok(())
        }
        Value::Str(_) => Err(BeCodeError::runtime(
            "text cannot be changed in place; build a new string instead",
            span,
        )),
        other => Err(BeCodeError::runtime(
            format!("cannot assign into {}", other.type_name()),
            span,
        )),
    }
}
