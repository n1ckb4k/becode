//! # Lexer (tokenizer)
//!
//! The lexer reads raw source text and turns it into a stream of [`Token`]s.
//! Like Python, BeCode uses indentation to delimit blocks, so the lexer
//! tracks indentation levels and emits [`TokenKind::Indent`] and
//! [`TokenKind::Dedent`] tokens. Whitespace and `#` comments are ignored.

use std::cmp::Ordering;

use crate::error::{BeCodeError, Span};

/// A single token together with its location in the source.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

/// The kind of a token.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Number(f64),
    Str(String),
    Ident(String),

    Plus, Minus, Star, Slash, Percent, StarStar,
    Eq, EqEq, Neq, Lt, Gt, Le, Ge, Bang,
    LParen, RParen, LBracket, RBracket, Comma, Dot,

    Newline,
    Indent,
    Dedent,
    Eof,
}

pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
    indent_stack: Vec<usize>,
    at_line_start: bool,
    done: bool,
    pending: Vec<Token>,
    pending_idx: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            chars: source.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
            indent_stack: vec![0],
            at_line_start: true,
            done: false,
            pending: Vec::new(),
            pending_idx: 0,
        }
    }

    /// Tokenize the whole source, returning a vector of tokens ending with
    /// `Eof`.
    pub fn tokenize(mut self) -> Result<Vec<Token>, BeCodeError> {
        let mut tokens = Vec::new();
        loop {
            let tok = self.next_token()?;
            let is_eof = matches!(tok.kind, TokenKind::Eof);
            tokens.push(tok.clone());
            if is_eof {
                break;
            }
        }
        Ok(tokens)
    }

    fn next_token(&mut self) -> Result<Token, BeCodeError> {
        // Return any queued pending tokens (e.g. multiple Dedents) in order.
        if self.pending_idx < self.pending.len() {
            let tok = self.pending[self.pending_idx].clone();
            self.pending_idx += 1;
            if self.pending_idx == self.pending.len() {
                self.pending.clear();
                self.pending_idx = 0;
            }
            return Ok(tok);
        }

        if self.done {
            return Ok(Token {
                kind: TokenKind::Eof,
                span: Span::new(self.line, self.col),
            });
        }

        // ---- handle indentation at the start of a line ----
        if self.at_line_start {
            self.at_line_start = false;
            let indent = self.count_indent()?;
            match indent.cmp(self.indent_stack.last().unwrap()) {
                Ordering::Greater => {
                    self.indent_stack.push(indent);
                    return Ok(Token {
                        kind: TokenKind::Indent,
                        span: Span::new(self.line, self.col),
                    });
                }
                Ordering::Less => {
                    let mut dedents = Vec::new();
                    while self.indent_stack.last() > Some(&indent) {
                        self.indent_stack.pop();
                        dedents.push(Span::new(self.line, self.col));
                    }
                    if self.indent_stack.last() != Some(&indent) {
                        return Err(BeCodeError::lexical(
                            "unexpected indent",
                            Span::new(self.line, self.col),
                        ));
                    }
                    // Queue dedents so they are emitted in the correct order.
                    for span in dedents.into_iter().rev() {
                        self.pending.push(Token {
                            kind: TokenKind::Dedent,
                            span,
                        });
                    }
                    // If there are queued dedents, return the first one now.
                    if !self.pending.is_empty() {
                        self.pending_idx = 0;
                        let tok = self.pending[0].clone();
                        self.pending_idx = 1;
                        if self.pending_idx == self.pending.len() {
                            self.pending.clear();
                            self.pending_idx = 0;
                        }
                        return Ok(tok);
                    }
                    // Otherwise fall through to tokenize the line content.
                }
                Ordering::Equal => {}
            }
        }

        // ---- skip spaces and comments ----
        self.skip_spaces_and_comments();

        // ---- end of line ----
        if self.is_at_newline() {
            self.advance_past_newline();
            self.at_line_start = true;
            return Ok(Token {
                kind: TokenKind::Newline,
                span: Span::new(self.line, self.col),
            });
        }

        // ---- end of file ----
        if self.is_at_eof() {
            self.done = true;
            // Emit Dedent for every remaining indent level > 0.
            while self.indent_stack.len() > 1 {
                self.indent_stack.pop();
                self.pending.push(Token {
                    kind: TokenKind::Dedent,
                    span: Span::new(self.line, self.col),
                });
            }
            self.pending.push(Token {
                kind: TokenKind::Eof,
                span: Span::new(self.line, self.col),
            });
            // Return the first pending token.
            self.pending_idx = 0;
            let tok = self.pending[0].clone();
            self.pending_idx = 1;
            if self.pending_idx == self.pending.len() {
                self.pending.clear();
                self.pending_idx = 0;
            }
            return Ok(tok);
        }

        // ---- tokenize the next real token on this line ----
        self.tokenize_one()
    }

    /// Count leading spaces on the current line and advance past them.
    fn count_indent(&mut self) -> Result<usize, BeCodeError> {
        let mut count = 0;
        while let Some(' ') = self.peek() {
            count += 1;
            self.advance();
        }
        if let Some('\t') = self.peek() {
            return Err(BeCodeError::lexical(
                "tabs are not allowed for indentation; use spaces",
                Span::new(self.line, self.col),
            ));
        }
        Ok(count)
    }

    /// Skip spaces, tabs, and `#` comments. Stops before a newline.
    fn skip_spaces_and_comments(&mut self) {
        loop {
            match self.peek() {
                Some(' ') | Some('\t') => {
                    self.advance();
                }
                Some('#') => {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.advance();
                    }
                }
                _ => break,
            }
        }
    }

    fn is_at_newline(&self) -> bool {
        matches!(self.peek(), Some('\n') | Some('\r'))
    }

    fn is_at_eof(&self) -> bool {
        self.pos >= self.chars.len()
    }

    fn advance_past_newline(&mut self) {
        if self.peek() == Some('\r') {
            self.advance();
        }
        if self.peek() == Some('\n') {
            self.advance();
        }
    }

    /// Tokenize the next real token (not indentation or newline).
    fn tokenize_one(&mut self) -> Result<Token, BeCodeError> {
        let span = Span::new(self.line, self.col);
        let c = self.peek().ok_or_else(|| {
            BeCodeError::lexical("unexpected end of input", span)
        })?;

        let kind = match c {
            '0'..='9' => self.read_number()?,
            '"' => TokenKind::Str(self.read_string()?),
            'a'..='z' | 'A'..='Z' | '_' => TokenKind::Ident(self.read_ident()),
            '+' => {
                self.advance();
                TokenKind::Plus
            }
            '-' => {
                self.advance();
                TokenKind::Minus
            }
            '*' => {
                if self.peek2('*') {
                    self.advance();
                    self.advance();
                    TokenKind::StarStar
                } else {
                    self.advance();
                    TokenKind::Star
                }
            }
            '/' => {
                self.advance();
                TokenKind::Slash
            }
            '%' => {
                self.advance();
                TokenKind::Percent
            }
            '=' => {
                if self.peek2('=') {
                    self.advance();
                    self.advance();
                    TokenKind::EqEq
                } else {
                    self.advance();
                    TokenKind::Eq
                }
            }
            '!' => {
                if self.peek2('=') {
                    self.advance();
                    self.advance();
                    TokenKind::Neq
                } else {
                    self.advance();
                    TokenKind::Bang
                }
            }
            '<' => {
                if self.peek2('=') {
                    self.advance();
                    self.advance();
                    TokenKind::Le
                } else {
                    self.advance();
                    TokenKind::Lt
                }
            }
            '>' => {
                if self.peek2('=') {
                    self.advance();
                    self.advance();
                    TokenKind::Ge
                } else {
                    self.advance();
                    TokenKind::Gt
                }
            }
            '(' => {
                self.advance();
                TokenKind::LParen
            }
            ')' => {
                self.advance();
                TokenKind::RParen
            }
            '[' => {
                self.advance();
                TokenKind::LBracket
            }
            ']' => {
                self.advance();
                TokenKind::RBracket
            }
            ',' => {
                self.advance();
                TokenKind::Comma
            }
            '.' => {
                self.advance();
                TokenKind::Dot
            }
            other => {
                return Err(BeCodeError::lexical(
                    format!("unexpected character '{}'", other),
                    span,
                ));
            }
        };

        Ok(Token { kind, span })
    }

    fn read_number(&mut self) -> Result<TokenKind, BeCodeError> {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '.' {
                s.push(c);
                self.advance();
            } else {
                break;
            }
        }
        let n: f64 = s.parse().map_err(|_| {
            BeCodeError::lexical("invalid number literal", Span::new(self.line, self.col))
        })?;
        Ok(TokenKind::Number(n))
    }

    fn read_string(&mut self) -> Result<String, BeCodeError> {
        self.advance(); // consume opening quote
        let mut s = String::new();
        loop {
            match self.peek() {
                Some('"') => {
                    self.advance();
                    return Ok(s);
                }
                Some('\\') => {
                    self.advance();
                    match self.peek() {
                        Some('n') => { s.push('\n'); self.advance(); }
                        Some('t') => { s.push('\t'); self.advance(); }
                        Some('r') => { s.push('\r'); self.advance(); }
                        Some('\\') => { s.push('\\'); self.advance(); }
                        Some('"') => { s.push('"'); self.advance(); }
                        Some(c) => { s.push(c); self.advance(); }
                        None => {
                            return Err(BeCodeError::lexical(
                                "unterminated string",
                                Span::new(self.line, self.col),
                            ));
                        }
                    }
                }
                Some('\n') | None => {
                    return Err(BeCodeError::lexical(
                        "unterminated string",
                        Span::new(self.line, self.col),
                    ));
                }
                Some(c) => { s.push(c); self.advance(); }
            }
        }
    }

    fn read_ident(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == '_' {
                s.push(c);
                self.advance();
            } else {
                break;
            }
        }
        s
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<char> {
        if self.pos >= self.chars.len() {
            return None;
        }
        let c = self.chars[self.pos];
        self.pos += 1;
        match c {
            '\n' => { self.line += 1; self.col = 1; }
            _ => { self.col += 1; }
        }
        Some(c)
    }

    /// Returns `true` if the character *after* the current one is `expected`.
    fn peek2(&self, expected: char) -> bool {
        self.chars.get(self.pos + 1).map_or(false, |&c| c == expected)
    }
}
