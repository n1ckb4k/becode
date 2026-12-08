//! # Abstract Syntax Tree (AST)
//!
//! The parser turns a stream of [`Token`]s (produced by the lexer) into a
//! tree of [`Stmt`] and [`Expr`] nodes. The interpreter then walks this tree
//! to run the program.

/// A statement: something that performs an action but does not produce a
/// value.
#[derive(Debug, Clone)]
pub enum Stmt {
    /// `print a, b, c` — print one or more values.
    Print { values: Vec<Expr> },
    /// `input [prompt]` — read text from the keyboard (returns a string).
    Input { prompt: Option<Expr> },
    /// `name is value` or `name = value` — create or change a variable.
    Assign { name: String, value: Expr },
    /// `if condition: ... otherwise: ...` — conditional block.
    If {
        condition: Expr,
        then_branch: Vec<Stmt>,
        else_branch: Vec<Stmt>,
    },
    /// `for i from start to end [step n]: ...` — counted loop.
    For {
        var: String,
        from: Expr,
        to: Expr,
        step: Option<Expr>,
        body: Vec<Stmt>,
    },
    /// `while condition: ...` — conditional loop.
    While { condition: Expr, body: Vec<Stmt> },
    /// `define name(params): ...` — function definition.
    Func { name: String, params: Vec<String>, body: Vec<Stmt> },
    /// `return [value]` — exit a function with a value.
    Return(Option<Expr>),
    /// A bare expression statement (usually a function call).
    Expr(Expr),
}

/// An expression: something that produces a value.
#[derive(Debug, Clone)]
pub enum Expr {
    Num(f64),
    Str(String),
    Bool(bool),
    Null,
    Var(String),
    List(Vec<Expr>),
    Binary { left: Box<Expr>, op: BinaryOp, right: Box<Expr> },
    Unary { op: UnaryOp, expr: Box<Expr> },
    Call { callee: Box<Expr>, args: Vec<Expr> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Plus, Minus, Star, Slash, Percent, StarStar,
    Eq, Neq, Lt, Gt, Le, Ge, And, Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp { Minus, Not }
