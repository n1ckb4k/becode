//! # Parser
//!
//! The parser turns a stream of [`Token`]s (produced by the lexer) into a
//! vector of [`Stmt`] nodes (the AST). It is a recursive-descent parser with
//! precedence climbing for expressions.

use crate::ast::{BinaryOp, Expr, Stmt, UnaryOp};
use crate::error::{BeCodeError, Span};
use crate::lexer::{Token, TokenKind};

// A shared end-of-file token returned when the parser runs past the input.
static EOF_TOKEN: Token = Token {
    kind: TokenKind::EOF,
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

    /// Return the current token without consuming it. The returned reference
    /// has lifetime `'a` (the lifetime of the token slice) so that it does not
    /// borrow `self`, allowing `self` to be mutated afterwards.
    fn peek(&self) -> &'a Token {
        let tokens = self.tokens;
        tokens.get(self.pos).unwrap_or(&EOF_TOKEN)
    }

    /// Return the current token and move past it.
    fn advance(&mut self) -> &'a Token {
        let tokens = self.tokens;
        let t = &tokens[self.pos];
        self.pos += 1;
        t
    }

    fn is_ident(&self, word: &str) -> bool {
        matches!(self.peek().kind, TokenKind::Ident(ref s) if s == word)
    }

    /// Expect the current token to be the keyword `word` and consume it.
    fn consume_ident(&mut self, word: &str) -> Result<Span, BeCodeError> {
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

    /// Expect the current token to have kind `kind`, consume it, and return
    /// its span.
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

    /// Skip any number of newline tokens (statement separators).
    fn skip_newlines(&mut self) {
        while matches!(self.peek().kind, TokenKind::Newline) {
            self.advance();
        }
    }

    /// Is the current token the start of a statement (not a block closer)?
    fn is_stmt_start(&self) -> bool {
        let t = self.peek();
        !matches!(t.kind, TokenKind::EOF | TokenKind::Newline)
            && !self.is_ident("end")
            && !self.is_ident("else")
    }

    /// Parse a complete program: statements separated by newlines, until EOF.
    pub fn parse(&mut self) -> Result<Vec<Stmt>, BeCodeError> {
        let mut stmts = Vec::new();
        self.skip_newlines();
        while self.is_stmt_start() {
            stmts.push(self.statement()?);
            self.skip_newlines();
        }
        Ok(stmts)
    }

    fn statement(&mut self) -> Result<Stmt, BeCodeError> {
        let t = self.peek();
        match &t.kind {
            TokenKind::Ident(word) => match word.as_str() {
                "if" => self.if_stmt(),
                "for" => self.for_stmt(),
                "while" => self.while_stmt(),
                "def" => self.func_stmt(),
                "return" => self.return_stmt(),
                _ => {
                    if self.next_is_eq() {
                        self.let_stmt()
                    } else {
                        self.expr_stmt()
                    }
                }
            },
            _ => self.expr_stmt(),
        }
    }

    /// `true` if the current token is an identifier and the following token
    /// is `=` (an assignment).
    fn next_is_eq(&self) -> bool {
        match self.tokens.get(self.pos + 1) {
            Some(Token { kind: TokenKind::Eq, .. }) => true,
            _ => false,
        }
    }

    /// `name = value`
    fn let_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        let name = self.read_ident()?;
        self.expect_kind(TokenKind::Eq)?;
        let value = self.expression()?;
        Ok(Stmt::Let { name, value })
    }

    /// Read an identifier token and return its string.
    fn read_ident(&mut self) -> Result<String, BeCodeError> {
        match self.advance().kind {
            TokenKind::Ident(ref n) => Ok(n.clone()),
            _ => Err(BeCodeError::parse(
                "expected identifier",
                self.peek().span,
            )),
        }
    }

    /// `if condition then ... [else ...] end`
    fn if_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        self.consume_ident("if")?;
        let condition = self.expression()?;
        self.consume_ident("then")?;
        self.skip_newlines();
        let then_branch = self.block_until(&["else", "end"])?;
        let else_branch = if self.is_ident("else") {
            self.consume_ident("else")?;
            self.skip_newlines();
            self.block_until(&["end"])?
        } else {
            Vec::new()
        };
        self.consume_ident("end")?;
        Ok(Stmt::If { condition, then_branch, else_branch })
    }

    /// `for i = start to end [step n] then ... end`
    fn for_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        self.consume_ident("for")?;
        let var = self.read_ident()?;
        self.expect_kind(TokenKind::Eq)?;
        let from = self.expression()?;
        self.consume_ident("to")?;
        let to = self.expression()?;
        let step = if self.is_ident("step") {
            self.consume_ident("step")?;
            Some(self.expression()?)
        } else {
            None
        };
        self.consume_ident("then")?;
        self.skip_newlines();
        let body = self.block_until(&["end"])?;
        self.consume_ident("end")?;
        Ok(Stmt::For { var, from, to, step, body })
    }

    /// `while condition then ... end`
    fn while_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        self.consume_ident("while")?;
        let condition = self.expression()?;
        self.consume_ident("then")?;
        self.skip_newlines();
        let body = self.block_until(&["end"])?;
        self.consume_ident("end")?;
        Ok(Stmt::While { condition, body })
    }

    /// `def name(params) then ... end`
    fn func_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        self.consume_ident("def")?;
        let name = self.read_ident()?;
        self.expect_kind(TokenKind::LParen)?;
        let mut params = Vec::new();
        if !matches!(self.peek().kind, TokenKind::RParen) {
            loop {
                let p = self.read_ident()?;
                params.push(p);
                if self.is_comma() {
                    self.advance();
                    continue;
                }
                break;
            }
        }
        self.expect_kind(TokenKind::RParen)?;
        self.consume_ident("then")?;
        self.skip_newlines();
        let body = self.block_until(&["end"])?;
        self.consume_ident("end")?;
        Ok(Stmt::Func { name, params, body })
    }

    /// `return [value]`
    fn return_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        self.consume_ident("return")?;
        let value = if self.is_stmt_end() {
            None
        } else {
            Some(self.expression()?)
        };
        Ok(Stmt::Return(value))
    }

    /// `true` if the current token ends a statement (newline, EOF, or a block
    /// closer).
    fn is_stmt_end(&self) -> bool {
        let t = self.peek();
        matches!(t.kind, TokenKind::Newline | TokenKind::EOF)
            || self.is_ident("end")
            || self.is_ident("else")
    }

    fn is_comma(&self) -> bool { matches!(self.peek().kind, TokenKind::Comma) }

    /// Parse statements until one of the `stop` keywords (or EOF) is reached.
    fn block_until(&mut self, stop: &[&str]) -> Result<Vec<Stmt>, BeCodeError> {
        let mut stmts = Vec::new();
        loop {
            let t = self.peek();
            if matches!(t.kind, TokenKind::EOF) {
                break;
            }
            if stop.iter().any(|w| self.is_ident(w)) {
                break;
            }
            stmts.push(self.statement()?);
            self.skip_newlines();
        }
        Ok(stmts)
    }

    /// A bare expression statement (usually a function call).
    fn expr_stmt(&mut self) -> Result<Stmt, BeCodeError> {
        let expr = self.expression()?;
        Ok(Stmt::Expr(expr))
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

    fn parse_comparison(&mut self) -> Result<Expr, BeCodeError> {
        let mut left = self.parse_term()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Lt => BinaryOp::Lt,
                TokenKind::Gt => BinaryOp::Gt,
                TokenKind::Le => BinaryOp::Le,
                TokenKind::Ge => BinaryOp::Ge,
                _ => return Ok(left),
            };
            self.advance();
            let right = self.parse_term()?;
            left = Expr::Binary { left: Box::new(left), op, right: Box::new(right) };
        }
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

    /// `**` is right associative: `2 ** 3 ** 2` means `2 ** (3 ** 2)`.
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
        let t = self.peek();
        match &t.kind {
            TokenKind::Minus => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary { op: UnaryOp::Minus, expr: Box::new(expr) })
            }
            TokenKind::Bang => {
                self.advance();
                let expr = self.parse_unary()?;
                Ok(Expr::Unary { op: UnaryOp::Not, expr: Box::new(expr) })
            }
            TokenKind::Ident(word) if word == "not" => {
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
            TokenKind::Ident(word) => match word.as_str() {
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
