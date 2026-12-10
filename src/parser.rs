//! # Parser
//!
//! The parser turns a stream of [`Token`]s (produced by the lexer) into a
//! vector of [`Stmt`] nodes (the AST). BeCode uses indentation-based blocks
//! (like Python): [`TokenKind::Indent`] and [`TokenKind::Dedent`] mark block
//! boundaries, and `then` introduces a block header.
//!
//! Blocks may also be written on a single line:
//!
//! ```text
//! if score is greater than 10 then print "high" otherwise print "low" end
//! ```

use crate::ast::{BinaryOp, Expr, ExprKind, Stmt, StmtKind, UnaryOp};
use crate::error::{BeCodeError, Span};
use crate::lexer::{Token, TokenKind};

// A shared end-of-file token returned when the parser runs past the input.
static EOF_TOKEN: Token = Token {
    kind: TokenKind::Eof,
    span: Span { line: 0, col: 0 },
};

pub struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    /// Whether `name arg arg` may be read as a call. Turned off while
    /// parsing the arguments of such a call so `f a b` is `f(a, b)` and
    /// not `f(a(b))`.
    allow_bare_calls: bool,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        Self {
            tokens,
            pos: 0,
            allow_bare_calls: true,
        }
    }

    fn peek(&self) -> &'a Token {
        self.tokens.get(self.pos).unwrap_or(&EOF_TOKEN)
    }

    /// The kind of the token `offset` positions ahead (clamped to EOF).
    fn peek_kind(&self, offset: usize) -> &'a TokenKind {
        self.tokens
            .get(self.pos + offset)
            .map(|t| &t.kind)
            .unwrap_or(&TokenKind::Eof)
    }

    fn advance(&mut self) -> &'a Token {
        let t = self.peek();
        self.pos += 1;
        t
    }

    fn is_eof(&self) -> bool {
        matches!(self.peek().kind, TokenKind::Eof)
    }

    /// Is the current token an identifier equal to `word`?
    fn is_ident(&self, word: &str) -> bool {
        matches!(self.peek().kind, TokenKind::Ident(ref s) if s == word)
    }

    /// Is the current token a newline?
    fn is_newline(&self) -> bool {
        matches!(self.peek().kind, TokenKind::Newline)
    }

    /// Is the current token a dedent?
    fn is_dedent(&self) -> bool {
        matches!(self.peek().kind, TokenKind::Dedent)
    }

    fn is_comma(&self) -> bool {
        matches!(self.peek().kind, TokenKind::Comma)
    }

    /// Is the current token the end of the current logical line?
    fn at_line_end(&self) -> bool {
        self.is_newline() || self.is_dedent() || self.is_eof()
    }

    /// Skip any number of newline tokens.
    fn skip_newlines(&mut self) {
        while self.is_newline() {
            self.advance();
        }
    }

    /// Is the current token the start of a statement?
    fn is_stmt_start(&self) -> bool {
        let t = self.peek();
        !matches!(
            t.kind,
            TokenKind::Eof | TokenKind::Newline | TokenKind::Dedent
        ) && !self.is_ident("otherwise")
            && !self.is_ident("elif")
            && !self.is_ident("end")
    }

    /// Parse a complete program: top-level statements separated by newlines.
    pub fn parse(&mut self) -> Result<Vec<Stmt>, BeCodeError> {
        let mut stmts = Vec::new();
        self.skip_newlines();
        loop {
            // Consume optional `end` keywords (blocks are terminated by
            // indentation, so `end` is a no-op if present).
            if self.is_ident("end") {
                self.advance();
                self.skip_newlines();
                continue;
            }
            if !self.is_stmt_start() {
                break;
            }
            stmts.push(self.statement()?);
            self.skip_newlines();
        }
        Ok(stmts)
    }

    /// Parse one statement.
    fn statement(&mut self) -> Result<Stmt, BeCodeError> {
        let span = self.peek().span;
        match self.peek().kind.clone() {
            TokenKind::Ident(word) => match word.as_str() {
                "print" => self.print_stmt(),
                "if" => self.if_stmt(),
                "for" => self.for_stmt(),
                "while" => self.while_stmt(),
                "define" => self.func_stmt(),
                "return" => self.return_stmt(),
                "break" => {
                    self.advance();
                    Ok(Stmt::new(StmtKind::Break, span))
                }
                "continue" => {
                    self.advance();
                    Ok(Stmt::new(StmtKind::Continue, span))
                }
                "end" => {
                    self.advance();
                    Ok(Stmt::new(
                        StmtKind::Expr(Expr::new(ExprKind::Null, span)),
                        span,
                    ))
                }
                _ => {
                    // Could be an assignment (`name is ...`, `name = ...`,
                    // `items[0] += ...`) or a bare expression statement.
                    if self.next_is_assign_op() {
                        self.assign_stmt()
                    } else {
                        let expr = self.expression()?;
                        let sp = expr.span;
                        Ok(Stmt::new(StmtKind::Expr(expr), sp))
                    }
                }
            },
            _ => {
                let expr = self.expression()?;
                let sp = expr.span;
                Ok(Stmt::new(StmtKind::Expr(expr), sp))
            }
        }
    }

    /// `true` if the tokens starting at the current position are the target
    /// of an assignment: `name`, optionally followed by any number of
    /// `[index]` suffixes, then `is`, `=`, or a compound operator.
    ///
    /// `is` only counts as assignment when it is *not* the start of a
    /// natural-language comparison (`is equal to`, `is greater than`, ...).
    fn next_is_assign_op(&self) -> bool {
        let mut i = 1;
        // Skip balanced `[ ... ]` index suffixes.
        while let TokenKind::LBracket = self.peek_kind(i) {
            let mut depth = 1usize;
            i += 1;
            while depth > 0 {
                match self.peek_kind(i) {
                    TokenKind::LBracket => depth += 1,
                    TokenKind::RBracket => depth -= 1,
                    TokenKind::Eof => return false,
                    _ => {}
                }
                i += 1;
            }
        }
        match self.peek_kind(i) {
            TokenKind::Eq
            | TokenKind::PlusEq
            | TokenKind::MinusEq
            | TokenKind::StarEq
            | TokenKind::SlashEq
            | TokenKind::PercentEq => true,
            TokenKind::Ident(w) if w == "is" => match self.peek_kind(i + 1) {
                TokenKind::Ident(w2) => {
                    !matches!(w2.as_str(), "equal" | "not" | "greater" | "less")
                }
                _ => true,
            },
            _ => false,
        }
    }

    // ---------- statements ----------

    /// `print a, b, c` (values may be separated by commas or spaces).
    fn print_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        let span = self.peek().span;
        self.advance(); // consume 'print'
        let mut values = Vec::new();
        loop {
            if self.at_line_end()
                || self.is_ident("end")
                || self.is_ident("otherwise")
                || self.is_ident("else")
                || self.is_ident("elif")
            {
                break;
            }
            values.push(self.expression()?);
            if self.is_comma() {
                self.advance();
            }
        }
        Ok(Stmt::new(StmtKind::Print { values }, span))
    }

    /// `name is value`, `name = value`, `name += value`, `items[0] is value`
    fn assign_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        let span = self.peek().span;
        let name = match self.advance().kind.clone() {
            TokenKind::Ident(n) => n,
            _ => unreachable!(),
        };
        let mut target = Expr::new(ExprKind::Var(name), span);
        while matches!(self.peek().kind, TokenKind::LBracket) {
            self.advance();
            let index = self.expression()?;
            self.expect_kind(TokenKind::RBracket)?;
            target = Expr::new(
                ExprKind::Index {
                    target: Box::new(target),
                    index: Box::new(index),
                },
                span,
            );
        }
        let compound = match self.peek().kind.clone() {
            TokenKind::Eq => {
                self.advance();
                None
            }
            TokenKind::Ident(w) if w == "is" => {
                self.advance();
                None
            }
            TokenKind::PlusEq => {
                self.advance();
                Some(BinaryOp::Plus)
            }
            TokenKind::MinusEq => {
                self.advance();
                Some(BinaryOp::Minus)
            }
            TokenKind::StarEq => {
                self.advance();
                Some(BinaryOp::Star)
            }
            TokenKind::SlashEq => {
                self.advance();
                Some(BinaryOp::Slash)
            }
            TokenKind::PercentEq => {
                self.advance();
                Some(BinaryOp::Percent)
            }
            _ => unreachable!(),
        };
        let value = self.expression()?;
        match &target.kind {
            ExprKind::Var(name) => {
                let name = name.clone();
                let value = match compound {
                    Some(op) => {
                        Expr::binary(Expr::new(ExprKind::Var(name.clone()), span), op, value)
                    }
                    None => value,
                };
                Ok(Stmt::new(StmtKind::Assign { name, value }, span))
            }
            ExprKind::Index { .. } => {
                let value = match compound {
                    Some(op) => Expr::binary(target.clone(), op, value),
                    None => value,
                };
                Ok(Stmt::new(StmtKind::IndexAssign { target, value }, span))
            }
            _ => unreachable!(),
        }
    }

    /// `if condition then` block [`otherwise` block] [`end`]
    fn if_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        let span = self.peek().span;
        self.advance(); // consume 'if'
        self.if_rest(span)
    }

    /// Parse everything after the `if` keyword.
    fn if_rest(&mut self, span: Span) -> Result<Stmt, BeCodeError> {
        let condition = self.expression()?;
        self.expect_ident("then")?;
        let then_branch = self.block()?;
        self.skip_newlines();
        let else_branch = if self.is_ident("otherwise") || self.is_ident("else") {
            self.advance();
            if self.is_ident("if") {
                // `otherwise if ...` behaves like `elif`.
                vec![self.if_stmt()?]
            } else {
                if self.is_ident("then") {
                    self.advance();
                }
                self.skip_newlines();
                self.block()?
            }
        } else if self.is_ident("elif") {
            self.advance();
            vec![self.if_rest(span)?]
        } else {
            Vec::new()
        };
        Ok(Stmt::new(
            StmtKind::If {
                condition,
                then_branch,
                else_branch,
            },
            span,
        ))
    }

    /// `for var from start to end [step n] then` block
    /// or `for var in list then` block
    fn for_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        let span = self.peek().span;
        self.advance(); // consume 'for'
        let var = match self.advance().kind.clone() {
            TokenKind::Ident(n) => n,
            _ => {
                return Err(BeCodeError::parse(
                    "expected variable name",
                    self.peek().span,
                ))
            }
        };
        if self.is_ident("in") {
            self.advance();
            let iterable = self.expression()?;
            self.expect_ident("then")?;
            let body = self.block()?;
            return Ok(Stmt::new(
                StmtKind::ForEach {
                    var,
                    iterable,
                    body,
                },
                span,
            ));
        }
        self.expect_ident("from")?;
        let from = self.expression()?;
        self.expect_ident("to")?;
        let to = self.expression()?;
        let step = if self.is_ident("step") {
            self.advance();
            Some(self.expression()?)
        } else {
            None
        };
        self.expect_ident("then")?;
        let body = self.block()?;
        Ok(Stmt::new(
            StmtKind::For {
                var,
                from,
                to,
                step,
                body,
            },
            span,
        ))
    }

    /// `while condition then` block
    fn while_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        let span = self.peek().span;
        self.advance(); // consume 'while'
        let condition = self.expression()?;
        self.expect_ident("then")?;
        let body = self.block()?;
        Ok(Stmt::new(StmtKind::While { condition, body }, span))
    }

    /// `define name(params) then` block
    fn func_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        let span = self.peek().span;
        self.advance(); // consume 'define'
        let name = match self.advance().kind.clone() {
            TokenKind::Ident(n) => n,
            _ => {
                return Err(BeCodeError::parse(
                    "expected function name",
                    self.peek().span,
                ))
            }
        };
        self.expect_kind(TokenKind::LParen)?;
        let mut params = Vec::new();
        if !matches!(self.peek().kind, TokenKind::RParen) {
            loop {
                let p = match self.advance().kind.clone() {
                    TokenKind::Ident(n) => n,
                    _ => {
                        return Err(BeCodeError::parse(
                            "expected parameter name",
                            self.peek().span,
                        ))
                    }
                };
                params.push(p);
                if self.is_comma() {
                    self.advance();
                    continue;
                }
                break;
            }
        }
        self.expect_kind(TokenKind::RParen)?;
        self.expect_ident("then")?;
        let body = self.block()?;
        Ok(Stmt::new(StmtKind::Func { name, params, body }, span))
    }

    /// `return [value]`
    fn return_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        let span = self.peek().span;
        self.advance(); // consume 'return'
        let value = if self.at_line_end()
            || self.is_ident("end")
            || self.is_ident("otherwise")
            || self.is_ident("else")
        {
            None
        } else {
            Some(self.expression()?)
        };
        Ok(Stmt::new(StmtKind::Return(value), span))
    }

    /// Parse a block: either an indented block (INDENT, statements, DEDENT)
    /// or an inline block running to `end`, `otherwise`, or the end of line.
    fn block(&mut self) -> Result<Vec<Stmt>, BeCodeError> {
        self.skip_newlines();
        if !matches!(self.peek().kind, TokenKind::Indent) {
            // Inline block: `if x then print x end`.
            let mut stmts = Vec::new();
            loop {
                if self.is_ident("end") {
                    self.advance();
                    break;
                }
                if self.at_line_end()
                    || self.is_ident("otherwise")
                    || self.is_ident("else")
                    || self.is_ident("elif")
                {
                    break;
                }
                stmts.push(self.statement()?);
            }
            return Ok(stmts);
        }
        self.advance(); // consume INDENT
        let mut stmts = Vec::new();
        loop {
            self.skip_newlines();
            if self.is_dedent() || self.is_eof() {
                break;
            }
            if self.is_ident("end") {
                // Optional `end` keyword: harmless, just consume it.
                self.advance();
                self.skip_newlines();
                continue;
            }
            stmts.push(self.statement()?);
            self.skip_newlines();
        }
        self.expect_kind(TokenKind::Dedent)?;
        Ok(stmts)
    }

    /// Expect the current token to be the keyword `word` and consume it.
    fn expect_ident(&mut self, word: &str) -> Result<Span, BeCodeError> {
        if self.is_ident(word) {
            let span = self.peek().span;
            self.advance();
            Ok(span)
        } else {
            Err(BeCodeError::parse(
                format!("expected keyword '{}'", word),
                self.peek().span,
            ))
        }
    }

    /// Expect the current token to have kind `kind` and consume it.
    fn expect_kind(&mut self, kind: TokenKind) -> Result<Span, BeCodeError> {
        if self.peek().kind == kind {
            let span = self.peek().span;
            self.advance();
            Ok(span)
        } else {
            Err(BeCodeError::parse(
                format!("expected token {:?}", kind),
                self.peek().span,
            ))
        }
    }

    // ---------- expressions (precedence climbing) ----------

    fn expression(&mut self) -> Result<Expr, BeCodeError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, BeCodeError> {
        let mut left = self.parse_and()?;
        while self.is_ident("or") {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::binary(left, BinaryOp::Or, right);
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, BeCodeError> {
        let mut left = self.parse_equality()?;
        while self.is_ident("and") {
            self.advance();
            let right = self.parse_equality()?;
            left = Expr::binary(left, BinaryOp::And, right);
        }
        Ok(left)
    }

    /// Equality (`==`, `!=`).
    fn parse_equality(&mut self) -> Result<Expr, BeCodeError> {
        let mut left = self.parse_comparison()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::EqEq => BinaryOp::Eq,
                TokenKind::Neq => BinaryOp::Neq,
                _ => return Ok(left),
            };
            self.advance();
            let right = self.parse_comparison()?;
            left = Expr::binary(left, op, right);
        }
    }

    /// Comparison: symbolic (`<`, `>`, `<=`, `>=`) or natural-language
    /// (`is equal to`, `is not equal to`, `is greater than`, ...).
    /// A bare `x is y` is plain equality.
    fn parse_comparison(&mut self) -> Result<Expr, BeCodeError> {
        let mut left = self.parse_term()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Lt => BinaryOp::Lt,
                TokenKind::Gt => BinaryOp::Gt,
                TokenKind::Le => BinaryOp::Le,
                TokenKind::Ge => BinaryOp::Ge,
                TokenKind::Ident(ref w) if w == "is" => {
                    return self.parse_is_comparison(left);
                }
                _ => return Ok(left),
            };
            self.advance();
            let right = self.parse_term()?;
            left = Expr::binary(left, op, right);
        }
    }

    /// Handle `is equal to`, `is not equal to`, `is greater than`, ... and
    /// plain `is` equality.
    fn parse_is_comparison(&mut self, left: Expr) -> Result<Expr, BeCodeError> {
        let natural = matches!(
            self.peek_kind(1),
            TokenKind::Ident(w) if matches!(w.as_str(), "equal" | "not" | "greater" | "less")
        );
        if !natural {
            self.advance(); // consume 'is'
            let right = self.parse_term()?;
            return Ok(Expr::binary(left, BinaryOp::Eq, right));
        }

        self.advance(); // consume 'is'
        let word = self.advance();
        let op = match &word.kind {
            TokenKind::Ident(w) => match w.as_str() {
                "equal" => {
                    self.expect_ident("to")?;
                    BinaryOp::Eq
                }
                "not" => {
                    self.expect_ident("equal")?;
                    self.expect_ident("to")?;
                    BinaryOp::Neq
                }
                "greater" => {
                    self.expect_ident("than")?;
                    if self.is_ident("or") {
                        self.advance();
                        self.expect_ident("equal")?;
                        self.expect_ident("to")?;
                        BinaryOp::Ge
                    } else {
                        BinaryOp::Gt
                    }
                }
                "less" => {
                    self.expect_ident("than")?;
                    if self.is_ident("or") {
                        self.advance();
                        self.expect_ident("equal")?;
                        self.expect_ident("to")?;
                        BinaryOp::Le
                    } else {
                        BinaryOp::Lt
                    }
                }
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        let right = self.parse_term()?;
        Ok(Expr::binary(left, op, right))
    }

    fn parse_term(&mut self) -> Result<Expr, BeCodeError> {
        let mut left = self.parse_factor()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinaryOp::Plus,
                TokenKind::Minus => BinaryOp::Minus,
                _ => return Ok(left),
            };
            self.advance();
            let right = self.parse_factor()?;
            left = Expr::binary(left, op, right);
        }
    }

    fn parse_factor(&mut self) -> Result<Expr, BeCodeError> {
        let mut left = self.parse_power()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinaryOp::Star,
                TokenKind::Slash => BinaryOp::Slash,
                TokenKind::Percent => BinaryOp::Percent,
                _ => return Ok(left),
            };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::binary(left, op, right);
        }
    }

    /// `**` is right associative.
    fn parse_power(&mut self) -> Result<Expr, BeCodeError> {
        let left = self.parse_unary()?;
        if matches!(self.peek().kind, TokenKind::StarStar) {
            self.advance();
            let right = self.parse_power()?;
            return Ok(Expr::binary(left, BinaryOp::StarStar, right));
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, BeCodeError> {
        let span = self.peek().span;
        match self.peek().kind {
            TokenKind::Minus => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::new(
                    ExprKind::Unary {
                        op: UnaryOp::Minus,
                        expr: Box::new(expr),
                    },
                    span,
                ))
            }
            TokenKind::Ident(ref w) if w == "not" => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::new(
                    ExprKind::Unary {
                        op: UnaryOp::Not,
                        expr: Box::new(expr),
                    },
                    span,
                ))
            }
            _ => self.parse_postfix(),
        }
    }

    /// A primary expression, followed by any number of calls and indexes.
    fn parse_postfix(&mut self) -> Result<Expr, BeCodeError> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.peek().kind {
                TokenKind::LParen => {
                    let span = expr.span;
                    self.advance(); // consume '('
                    let mut args = Vec::new();
                    if !matches!(self.peek().kind, TokenKind::RParen) {
                        loop {
                            args.push(self.expression()?);
                            if self.is_comma() {
                                self.advance();
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect_kind(TokenKind::RParen)?;
                    expr = Expr::new(
                        ExprKind::Call {
                            callee: Box::new(expr),
                            args,
                        },
                        span,
                    );
                }
                TokenKind::LBracket => {
                    let span = expr.span;
                    self.advance(); // consume '['
                    let index = self.expression()?;
                    self.expect_kind(TokenKind::RBracket)?;
                    expr = Expr::new(
                        ExprKind::Index {
                            target: Box::new(expr),
                            index: Box::new(index),
                        },
                        span,
                    );
                }
                _ => break,
            }
        }
        // Space-separated call: `draw_circle x y 20 "red"` or `cheer "Ada"`.
        // Only a plain name can be the thing being called, and arguments are
        // parsed without this rule so each one is a single expression.
        if self.allow_bare_calls && matches!(expr.kind, ExprKind::Var(_)) && self.starts_bare_arg()
        {
            let span = expr.span;
            self.allow_bare_calls = false;
            let mut args = Vec::new();
            while self.starts_bare_arg() {
                args.push(self.expression()?);
            }
            self.allow_bare_calls = true;
            expr = Expr::new(
                ExprKind::Call {
                    callee: Box::new(expr),
                    args,
                },
                span,
            );
        }
        Ok(expr)
    }

    /// Can the current token be an argument of a space-separated call?
    /// Keywords and operators are excluded so `if x then` is not `if(x)`.
    fn starts_bare_arg(&self) -> bool {
        match &self.peek().kind {
            TokenKind::Number(_) | TokenKind::Str(_) => true,
            TokenKind::Ident(w) => !matches!(
                w.as_str(),
                "then"
                    | "otherwise"
                    | "else"
                    | "elif"
                    | "end"
                    | "and"
                    | "or"
                    | "is"
                    | "from"
                    | "to"
                    | "step"
                    | "in"
                    | "not"
            ),
            _ => false,
        }
    }

    /// Can the current token start an expression? Used to decide whether
    /// `input` was written with a bare prompt: `name is input "Name? "`.
    fn starts_expr(&self) -> bool {
        matches!(
            self.peek().kind,
            TokenKind::Number(_)
                | TokenKind::Str(_)
                | TokenKind::Ident(_)
                | TokenKind::LParen
                | TokenKind::LBracket
                | TokenKind::Minus
                | TokenKind::Bang
        )
    }

    fn parse_primary(&mut self) -> Result<Expr, BeCodeError> {
        let t = self.advance();
        let span = t.span;
        match &t.kind {
            TokenKind::Number(n) => Ok(Expr::new(ExprKind::Num(*n), span)),
            TokenKind::Str(s) => Ok(Expr::new(ExprKind::Str(s.clone()), span)),
            TokenKind::Ident(ref word) => match word.as_str() {
                "true" => Ok(Expr::new(ExprKind::Bool(true), span)),
                "false" => Ok(Expr::new(ExprKind::Bool(false), span)),
                "null" => Ok(Expr::new(ExprKind::Null, span)),
                "input" => {
                    // `input` reads a line from the keyboard. The prompt can
                    // be written with or without parentheses:
                    //     name is input "Name? "
                    //     name is input("Name? ")
                    if matches!(self.peek().kind, TokenKind::LParen) {
                        // Let parse_postfix build the normal call.
                        Ok(Expr::new(ExprKind::Var("input".to_string()), span))
                    } else if self.starts_expr() {
                        let prompt = self.expression()?;
                        Ok(Expr::new(
                            ExprKind::Call {
                                callee: Box::new(Expr::new(
                                    ExprKind::Var("input".to_string()),
                                    span,
                                )),
                                args: vec![prompt],
                            },
                            span,
                        ))
                    } else {
                        Ok(Expr::new(
                            ExprKind::Call {
                                callee: Box::new(Expr::new(
                                    ExprKind::Var("input".to_string()),
                                    span,
                                )),
                                args: Vec::new(),
                            },
                            span,
                        ))
                    }
                }
                name => Ok(Expr::new(ExprKind::Var(name.to_string()), span)),
            },
            TokenKind::LBracket => {
                let mut items = Vec::new();
                if !matches!(self.peek().kind, TokenKind::RBracket) {
                    loop {
                        items.push(self.expression()?);
                        if self.is_comma() {
                            self.advance();
                            continue;
                        }
                        break;
                    }
                }
                self.expect_kind(TokenKind::RBracket)?;
                Ok(Expr::new(ExprKind::List(items), span))
            }
            TokenKind::LParen => {
                let expr = self.expression()?;
                self.expect_kind(TokenKind::RParen)?;
                Ok(expr)
            }
            _ => Err(BeCodeError::parse(
                format!("unexpected token {:?}", t.kind),
                span,
            )),
        }
    }
}
