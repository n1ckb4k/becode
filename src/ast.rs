//! # Abstract Syntax Tree (AST)
//!
//! The parser turns a stream of [`Token`]s (produced by the lexer) into a
//! tree of [`Stmt`] and [`Expr`] nodes. The interpreter then walks this tree
//! to run the program.
//!
//! Every node carries a [`Span`] pointing at the source location it was
//! parsed from. The interpreter uses those spans to report errors on the
//! exact line and column where a problem happened instead of a generic
//! location.

use crate::error::Span;

/// A statement together with the source location it came from.
#[derive(Debug, Clone)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

impl Stmt {
    pub fn new(kind: StmtKind, span: Span) -> Self {
        Self { kind, span }
    }
}

/// A statement: something that performs an action but does not produce a
/// value.
#[derive(Debug, Clone)]
pub enum StmtKind {
    /// `print a, b, c` — print one or more values.
    Print { values: Vec<Expr> },
    /// `name is value` or `name = value` — create or change a variable.
    Assign { name: String, value: Expr },
    /// `items[0] is value` — replace one item of a list. `target` is the
    /// complete indexed expression (`items[0]`, or `grid[0][1]`).
    IndexAssign { target: Expr, value: Expr },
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
    /// `for item in list: ...` — loop over every item of a list or text.
    ForEach {
        var: String,
        iterable: Expr,
        body: Vec<Stmt>,
    },
    /// `while condition: ...` — conditional loop.
    While { condition: Expr, body: Vec<Stmt> },
    /// `define name(params): ...` — function definition.
    Func {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    /// `return [value]` — exit a function with a value.
    Return(Option<Expr>),
    /// `break` — leave the innermost loop.
    Break,
    /// `continue` — jump to the next iteration of the innermost loop.
    Continue,
    /// A bare expression statement (usually a function call).
    Expr(Expr),
}

/// An expression together with the source location it came from.
#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

impl Expr {
    pub fn new(kind: ExprKind, span: Span) -> Self {
        Self { kind, span }
    }

    /// Build a binary expression whose span covers the left operand.
    pub fn binary(left: Expr, op: BinaryOp, right: Expr) -> Self {
        let span = left.span;
        Self::new(
            ExprKind::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            },
            span,
        )
    }
}

/// An expression: something that produces a value.
#[derive(Debug, Clone)]
pub enum ExprKind {
    Num(f64),
    Str(String),
    Bool(bool),
    Null,
    Var(String),
    List(Vec<Expr>),
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    /// `target[index]` for lists and text.
    Index {
        target: Box<Expr>,
        index: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    StarStar,
    Eq,
    Neq,
    Lt,
    Gt,
    Le,
    Ge,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Minus,
    Not,
}
