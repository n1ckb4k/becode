//! # Values and scopes
//!
//! Every piece of data in a BeCode program is a [`Value`]: numbers, strings,
//! booleans, `null`, lists, and functions. BeCode is dynamically typed, so a
//! variable can hold any kind of value at any time.
//!
//! [`Env`] is a scope that maps names to values. Scopes form a chain so that a
//! function call can create a new local scope that still sees variables from
//! the scope where the function was defined (a closure).

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use crate::ast::Stmt;
use crate::error::{BeCodeError, Span};

/// The signature of every built-in function.
pub type BuiltinFn =
    dyn Fn(&mut crate::interpreter::Interpreter, &[Value]) -> Result<Value, BeCodeError>;

/// A scope: a map from variable names to values, plus an optional parent scope.
#[derive(Clone)]
pub struct Env {
    /// Variables defined directly in this scope.
    pub values: HashMap<String, Value>,
    /// The enclosing scope, if any (used for closures and globals).
    pub parent: Option<Rc<RefCell<Env>>>,
}

impl Default for Env {
    fn default() -> Self {
        Self::new()
    }
}

impl Env {
    pub fn new() -> Self {
        Self {
            values: HashMap::new(),
            parent: None,
        }
    }

    pub fn with_parent(parent: Rc<RefCell<Env>>) -> Self {
        Self {
            values: HashMap::new(),
            parent: Some(parent),
        }
    }

    /// Define (or overwrite) a name in the *current* scope only.
    pub fn define(&mut self, name: String, value: Value) {
        self.values.insert(name, value);
    }

    /// Assign to a name that already exists, searching the scope chain.
    /// Returns `false` if the name is not defined anywhere (in which case
    /// the caller should create it with [`Env::define`]).
    ///
    /// Updating an existing name instead of always shadowing it keeps
    /// closures working: `count is count + 1` inside a nested function
    /// updates the outer `count`.
    pub fn assign(&mut self, name: &str, value: Value) -> bool {
        if self.values.contains_key(name) {
            self.values.insert(name.to_string(), value);
            return true;
        }
        if let Some(parent) = &self.parent {
            return parent.borrow_mut().assign(name, value);
        }
        false
    }

    /// Look up a name, walking up the scope chain. Returns `None` if the name
    /// is not defined anywhere.
    pub fn get(&self, name: &str) -> Option<Value> {
        if let Some(v) = self.values.get(name) {
            return Some(v.clone());
        }
        if let Some(parent) = &self.parent {
            return parent.borrow().get(name);
        }
        None
    }
}

/// A runtime value.
#[derive(Clone)]
pub enum Value {
    /// A number (integer or floating point).
    Num(f64),
    /// A string of text.
    Str(String),
    /// A boolean: `true` or `false`.
    Bool(bool),
    /// The absence of a value.
    Null,
    /// An ordered list of values.
    List(Vec<Value>),
    /// A function defined in BeCode source (`define name(params): ...`).
    Function {
        /// The parameter names.
        params: Vec<String>,
        /// The function body.
        body: Rc<Vec<Stmt>>,
        /// The scope in which the function was defined (closure).
        closure: Rc<RefCell<Env>>,
    },
    /// A built-in function provided by the language or the game module.
    Builtin {
        /// The name shown in error messages.
        name: String,
        /// The implementation. Receives the interpreter and the argument values.
        func: Rc<BuiltinFn>,
    },
}

impl Value {
    /// Returns `true` if this value is "truthy". Only `null` and `false` are
    /// falsy; everything else (including `0` and `""`) is truthy, which keeps
    /// the rules simple for beginners.
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Bool(b) => *b,
            _ => true,
        }
    }

    /// Convert the value to a 64-bit float, if possible.
    pub fn as_num(&self, span: Span) -> Result<f64, BeCodeError> {
        match self {
            Value::Num(n) => Ok(*n),
            other => Err(BeCodeError::runtime(
                format!("expected a number, got {}", other.type_name()),
                span,
            )),
        }
    }

    /// Convert the value to a string, if possible.
    pub fn as_str(&self, span: Span) -> Result<String, BeCodeError> {
        match self {
            Value::Str(s) => Ok(s.clone()),
            other => Err(BeCodeError::runtime(
                format!("expected text, got {}", other.type_name()),
                span,
            )),
        }
    }

    /// A human readable name for the type of this value.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Num(_) => "number",
            Value::Str(_) => "text",
            Value::Bool(_) => "boolean",
            Value::Null => "null",
            Value::List(_) => "list",
            Value::Function { .. } => "function",
            Value::Builtin { .. } => "builtin function",
        }
    }

    /// Returns `true` if this value can be called like a function.
    pub fn is_callable(&self) -> bool {
        matches!(self, Value::Function { .. } | Value::Builtin { .. })
    }
}

impl fmt::Display for Value {
    /// Human readable form, used by `print` and `str(...)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Num(n) => {
                // Whole numbers print without a trailing ".0". The range
                // check keeps very large values from saturating the i64 cast.
                if n.fract() == 0.0 && n.is_finite() && n.abs() < 9.0e15 {
                    write!(f, "{}", *n as i64)
                } else {
                    write!(f, "{}", n)
                }
            }
            Value::Str(s) => write!(f, "{}", s),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Null => write!(f, "null"),
            Value::List(items) => {
                let parts: Vec<String> = items.iter().map(|v| v.to_string()).collect();
                write!(f, "[{}]", parts.join(", "))
            }
            Value::Function { .. } => write!(f, "<function>"),
            Value::Builtin { name, .. } => write!(f, "<builtin {}>", name),
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Num(a), Value::Num(b)) => (a - b).abs() < 1e-9,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Null, Value::Null) => true,
            (Value::List(a), Value::List(b)) => a == b,
            _ => false,
        }
    }
}
