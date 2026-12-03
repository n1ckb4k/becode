//! # Abstract Syntax Tree (AST)
//!
//! The parser turns a flat stream of tokens into a tree of [`Stmt`] and
//! [`Expr`] nodes. The interpreter then walks this tree to run the program.

/// A statement: something that performs an action but does not produce a
/// value.
#[derive(Debug, Clone)]
pub enum Stmt {
    /// `name = value` — create or change a variable.
    Let { name: String, value: Expr },
    /// A bare expression, usually a function call such as `print("hi")`.
    Expr(Expr),
    /// `if condition then ... else ... end`
    If {
        condition: Expr,
        then_branch: Vec<Stmt>,
        else_branch: Vec<Stmt>,
    },
    /// `for i = start to end [step n] ... end`
    For {
        var: String,
        from: Expr,
        to: Expr,
        step: Option<Expr>,
        body: Vec<Stmt>,
    },
    /// `while condition ... end`
    While { condition: Expr, body: Vec<Stmt> },
    /// `def name(params) then ... end`
    Func { name: String, params: Vec<String>, body: Vec<Stmt> },
    /// `return [value]`
    Return(Option<Expr>),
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
