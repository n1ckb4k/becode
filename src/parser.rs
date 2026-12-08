//! # Parser
//!
//! The parser turns a stream of [`Token`]s (produced by the lexer) into a
//! vector of [`Stmt`] nodes (the AST). BeCode uses indentation-based blocks
//! (like Python): [`TokenKind::Indent`] and [`TokenKind::Dedent`] mark block
//! boundaries, and `then` introduces a block header.

use crate::ast::{BinaryOp, Expr, Stmt, UnaryOp};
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
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &'a Token {
        let tokens = self.tokens;
        tokens.get(self.pos).unwrap_or(&EOF_TOKEN)
    }

    fn advance(&mut self) -> &'a Token {
        let t = self.peek();
        self.pos += 1;
        t
    }

    fn is_eof(&self) -> bool { matches!(self.peek().kind, TokenKind::Eof) }

    /// Is the current token an identifier equal to `word`?
    fn is_ident(&self, word: &str) -> bool {
        matches!(self.peek().kind, TokenKind::Ident(ref s) if s == word)
    }

    /// Is the current token a newline?
    fn is_newline(&self) -> bool { matches!(self.peek().kind, TokenKind::Newline) }

    /// Is the current token a dedent?
    fn is_dedent(&self) -> bool { matches!(self.peek().kind, TokenKind::Dedent) }

    /// Is the current token an indent?
    #[allow(dead_code)]
    fn is_indent(&self) -> bool { matches!(self.peek().kind, TokenKind::Indent) }

    /// Skip any number of newline tokens.
    fn skip_newlines(&mut self) {
        while self.is_newline() {
            self.advance();
        }
    }

    /// Is the current token the start of a statement?
    fn is_stmt_start(&self) -> bool {
        let t = self.peek();
        !matches!(t.kind, TokenKind::Eof | TokenKind::Newline | TokenKind::Dedent)
            && !self.is_ident("otherwise")
            && !self.is_ident("end")
    }

    /// Parse a complete program: top-level statements separated by newlines.
    pub fn parse(&mut self) -> Result<Vec<Stmt>, BeCodeError> {
        let mut stmts = Vec::new();
        self.skip_newlines();
        loop {
            // Consume optional `end` keywords (blocks are terminated by indentation,
            // so `end` is just a no-op if present).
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
        let t = self.peek();
        match &t.kind {
            TokenKind::Ident(word) => match word.as_str() {
                "print" => self.print_stmt(),
                "input" => self.input_stmt(),
                "if" => self.if_stmt(),
                "for" => self.for_stmt(),
                "while" => self.while_stmt(),
                "define" => self.func_stmt(),
                "return" => self.return_stmt(),
                "end" => {
                    self.advance();
                    Ok(Stmt::Expr(Expr::Null))
                }
                _ => {
                    // Could be an assignment (`name is ...` or `name = ...`)
                    // or a bare expression statement.
                    if self.next_is_assign_op() {
                        self.assign_stmt()
                    } else {
                        let expr = self.expression()?;
                        Ok(Stmt::Expr(expr))
                    }
                }
            },
            _ => {
                let expr = self.expression()?;
                Ok(Stmt::Expr(expr))
            }
        }
    }

    /// `true` if the current token is an identifier followed by `is` or `=`
    /// (an assignment), but not `is equal to` / `is not equal to` etc.
    /// (those are comparisons, handled in the expression parser).
    fn next_is_assign_op(&self) -> bool {
        match self.tokens.get(self.pos + 1) {
            Some(Token { kind: TokenKind::Eq, .. }) => true,
            Some(Token { kind: TokenKind::Ident(ref w), .. }) if w == "is" => {
                match self.tokens.get(self.pos + 2) {
                    Some(Token { kind: TokenKind::Ident(ref w2), .. }) => {
                        // If `is` is followed by comparison words, it's a comparison, not assignment
                        !matches!(w2.as_str(), "equal" | "not" | "greater" | "less")
                    }
                    _ => true, // `is` followed by something else is an assignment
                }
            }
            _ => false,
        }
    }

    // ---------- statements ----------

    /// `print a, b, c`
    fn print_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        self.advance(); // consume 'print'
        let mut values = Vec::new();
        loop {
            self.skip_newlines();
            if self.is_newline() || self.is_dedent() || self.is_eof() {
                break;
            }
            values.push(self.expression()?);
            if self.is_comma() {
                self.advance();
                continue;
            }
            break;
        }
        Ok(Stmt::Print { values })
    }

    /// `input [prompt]`
    fn input_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        self.advance(); // consume 'input'
        let prompt = if self.is_newline() || self.is_dedent() || self.is_eof() || self.is_comma() {
            None
        } else {
            Some(self.expression()?)
        };
        Ok(Stmt::Input { prompt })
    }

    /// `name is value` or `name = value`
    fn assign_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        let name = match self.advance().kind {
            TokenKind::Ident(ref n) => n.clone(),
            _ => unreachable!(),
        };
        // Consume 'is' or '='
        if self.is_ident("is") {
            self.advance();
        } else {
            self.expect_kind(TokenKind::Eq)?;
        }
        let value = self.expression()?;
        Ok(Stmt::Assign { name, value })
    }

    /// `if condition then` block [`otherwise then` block]
    fn if_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        self.advance(); // consume 'if'
        let condition = self.expression()?;
        self.expect_ident("then")?;
        let then_branch = self.block()?;
        self.skip_newlines();
        let else_branch = if self.is_ident("otherwise") {
            self.advance();
            if self.is_ident("then") {
                self.advance();
            }
            self.skip_newlines();
            self.block()?
        } else {
            Vec::new()
        };
        Ok(Stmt::If { condition, then_branch, else_branch })
    }

    /// `for var from start to end [step n] then` block
    fn for_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        self.advance(); // consume 'for'
        let var = match self.advance().kind {
            TokenKind::Ident(ref n) => n.clone(),
            _ => return Err(BeCodeError::parse("expected variable name", self.peek().span)),
        };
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
        Ok(Stmt::For { var, from, to, step, body })
    }

    /// `while condition then` block
    fn while_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        self.advance(); // consume 'while'
        let condition = self.expression()?;
        self.expect_ident("then")?;
        let body = self.block()?;
        Ok(Stmt::While { condition, body })
    }

    /// `define name(params) then` block
    fn func_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        self.advance(); // consume 'define'
        let name = match self.advance().kind {
            TokenKind::Ident(ref n) => n.clone(),
            _ => return Err(BeCodeError::parse("expected function name", self.peek().span)),
        };
        self.expect_kind(TokenKind::LParen)?;
        let mut params = Vec::new();
        if !matches!(self.peek().kind, TokenKind::RParen) {
            loop {
                let p = match self.advance().kind {
                    TokenKind::Ident(ref n) => n.clone(),
                    _ => return Err(BeCodeError::parse("expected parameter name", self.peek().span)),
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
        Ok(Stmt::Func { name, params, body })
    }

    /// `return [value]`
    fn return_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        self.advance(); // consume 'return'
        let value = if self.is_newline() || self.is_dedent() || self.is_eof() {
            None
        } else {
            Some(self.expression()?)
        };
        Ok(Stmt::Return(value))
    }

    fn is_comma(&self) -> bool { matches!(self.peek().kind, TokenKind::Comma) }

    /// Parse an indented block: INDENT, statements, DEDENT.
    fn block(&mut self) -> Result<Vec<Stmt>, BeCodeError> {
        self.skip_newlines();
        self.expect_kind(TokenKind::Indent)?;
        let mut stmts = Vec::new();
        loop {
            self.skip_newlines();
            if self.is_dedent() || self.is_eof() {
                break;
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

    fn expression(&mut self) -> Result<Expr, BeCodeError> { self.parse_or() }

    fn parse_or(&mut self) -> Result<Expr, BeCodeError> {
        let mut left = self.parse_and()?;
        while self.is_ident("or") {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::Binary { left: Box::new(left), op: BinaryOp::Or, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, BeCodeError> {
        let mut left = self.parse_equality()?;
        while self.is_ident("and") {
            self.advance();
            let right = self.parse_equality()?;
            left = Expr::Binary { left: Box::new(left), op: BinaryOp::And, right: Box::new(right) };
        }
        Ok(left)
    }

    /// Equality and comparison, including natural-language `is ...` forms.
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
            left = Expr::Binary { left: Box::new(left), op, right: Box::new(right) };
        }
    }

    /// Comparison: symbolic (`<`, `>`, `<=`, `>=`) or natural-language
    /// (`is equal to`, `is not equal to`, `is greater than`, etc.).
    fn parse_comparison(&mut self) -> Result<Expr, BeCodeError> {
        let mut left = self.parse_term()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Lt => BinaryOp::Lt,
                TokenKind::Gt => BinaryOp::Gt,
                TokenKind::Le => BinaryOp::Le,
                TokenKind::Ge => BinaryOp::Ge,
                TokenKind::Ident(ref w) if w == "is" => {
                    // Look ahead for natural-language comparison operators.
                    return self.parse_is_comparison(left);
                }
                _ => return Ok(left),
            };
            self.advance();
            let right = self.parse_term()?;
            left = Expr::Binary { left: Box::new(left), op, right: Box::new(right) };
        }
    }

    /// Handle `is equal to`, `is not equal to`, `is greater than`, etc.
    fn parse_is_comparison(&mut self, left: Expr) -> Result<Expr, BeCodeError> {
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
                    // Handle "greater than or equal to"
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
                    // Handle "less than or equal to"
                    if self.is_ident("or") {
                        self.advance();
                        self.expect_ident("equal")?;
                        self.expect_ident("to")?;
                        BinaryOp::Le
                    } else {
                        BinaryOp::Lt
                    }
                }
                _ => return Err(BeCodeError::parse(
                    "expected 'equal to', 'not equal to', 'greater than', 'less than', 'greater than or equal to', or 'less than or equal to' after 'is'",
                    word.span,
                )),
            },
            _ => return Err(BeCodeError::parse(
                "expected 'equal to', 'not equal to', 'greater than', 'less than', 'greater than or equal to', or 'less than or equal to' after 'is'",
                word.span,
            )),
        };
        let right = self.parse_term()?;
        Ok(Expr::Binary { left: Box::new(left), op, right: Box::new(right) })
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
            left = Expr::Binary { left: Box::new(left), op, right: Box::new(right) };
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
            left = Expr::Binary { left: Box::new(left), op, right: Box::new(right) };
        }
    }

    /// `**` is right associative.
    fn parse_power(&mut self) -> Result<Expr, BeCodeError> {
        let left = self.parse_unary()?;
        if matches!(self.peek().kind, TokenKind::StarStar) {
            self.advance();
            let right = self.parse_power()?;
            return Ok(Expr::Binary { left: Box::new(left), op: BinaryOp::StarStar, right: Box::new(right) });
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, BeCodeError> {
        match self.peek().kind {
            TokenKind::Minus => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary { op: UnaryOp::Minus, expr: Box::new(expr) })
            }
            TokenKind::Ident(ref w) if w == "not" => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary { op: UnaryOp::Not, expr: Box::new(expr) })
            }
            _ => self.parse_postfix(),
        }
    }

    /// A primary expression, followed by any number of function calls.
    fn parse_postfix(&mut self) -> Result<Expr, BeCodeError> {
        let mut expr = self.parse_primary()?;
        loop {
            if matches!(self.peek().kind, TokenKind::LParen) {
                self.advance(); // consume '('
                let mut args = Vec::new();
                if !matches!(self.peek().kind, TokenKind::RParen) {
                    loop {
                        args.push(self.expression()?);
                        if self.is_comma() { self.advance(); continue; }
                        break;
                    }
                }
                self.expect_kind(TokenKind::RParen)?;
                expr = Expr::Call { callee: Box::new(expr), args };
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, BeCodeError> {
        let t = self.advance();
        match &t.kind {
            TokenKind::Number(n) => Ok(Expr::Num(*n)),
            TokenKind::Str(s) => Ok(Expr::Str(s.clone())),
            TokenKind::Ident(ref word) => match word.as_str() {
                "true" => Ok(Expr::Bool(true)),
                "false" => Ok(Expr::Bool(false)),
                "null" => Ok(Expr::Null),
                name => Ok(Expr::Var(name.to_string())),
            },
            TokenKind::LBracket => {
                let mut items = Vec::new();
                if !matches!(self.peek().kind, TokenKind::RBracket) {
                    loop {
                        items.push(self.expression()?);
                        if self.is_comma() { self.advance(); continue; }
                        break;
                    }
                }
                self.expect_kind(TokenKind::RBracket)?;
                Ok(Expr::List(items))
            }
            TokenKind::LParen => {
                let expr = self.expression()?;
                self.expect_kind(TokenKind::RParen)?;
                Ok(expr)
            }
            _ => Err(BeCodeError::parse(
                format!("unexpected token {:?}", t.kind),
                t.span,
            )),
        }
    }
}
