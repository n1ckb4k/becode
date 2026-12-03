//! # Lexer (tokenizer)
//!
//! The lexer reads raw source text and turns it into a stream of [`Token`]s.
//! It ignores whitespace and `#` comments, and remembers exactly where each
//! token lives so that errors can point at the right place in the source.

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
    EOF,
}

pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self { chars: source.chars().collect(), pos: 0, line: 1, col: 1 }
    }

    /// Tokenize the whole source, returning a vector of tokens ending with
    /// `EOF`.
    pub fn tokenize(mut self) -> Result<Vec<Token>, BeCodeError> {
        let mut tokens = Vec::new();
        loop {
            let tok = self.next_token()?;
            tokens.push(tok.clone());
            if matches!(tok.kind, TokenKind::EOF) {
                break;
            }
        }
        Ok(tokens)
    }

    fn next_token(&mut self) -> Result<Token, BeCodeError> {
        self.skip_whitespace_and_comments();
        let span = Span::new(self.line, self.col);
        let c = match self.peek() {
            Some(c) => c,
            None => return Ok(Token { kind: TokenKind::EOF, span }),
        };

        let kind = match c {
            '0'..='9' => self.read_number()?,
            '"' => TokenKind::Str(self.read_string()?),
            'a'..='z' | 'A'..='Z' | '_' => TokenKind::Ident(self.read_ident()),
            '+' => { self.advance(); TokenKind::Plus }
            '-' => { self.advance(); TokenKind::Minus }
            '*' => {
                if self.peek2('*') { self.advance(); self.advance(); TokenKind::StarStar }
                else { self.advance(); TokenKind::Star }
            }
            '/' => { self.advance(); TokenKind::Slash }
            '%' => { self.advance(); TokenKind::Percent }
            '=' => {
                if self.peek2('=') { self.advance(); self.advance(); TokenKind::EqEq }
                else { self.advance(); TokenKind::Eq }
            }
            '!' => {
                if self.peek2('=') { self.advance(); self.advance(); TokenKind::Neq }
                else { self.advance(); TokenKind::Bang }
            }
            '<' => {
                if self.peek2('=') { self.advance(); self.advance(); TokenKind::Le }
                else { self.advance(); TokenKind::Lt }
            }
            '>' => {
                if self.peek2('=') { self.advance(); self.advance(); TokenKind::Ge }
                else { self.advance(); TokenKind::Gt }
            }
            '(' => { self.advance(); TokenKind::LParen }
            ')' => { self.advance(); TokenKind::RParen }
            '[' => { self.advance(); TokenKind::LBracket }
            ']' => { self.advance(); TokenKind::RBracket }
            ',' => { self.advance(); TokenKind::Comma }
            '.' => { self.advance(); TokenKind::Dot }
            '\n' | '\r' => {
                self.advance();
                TokenKind::Newline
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

    /// Skip spaces, tabs, carriage returns, and `#` comments. Stops before a
    /// newline so that the caller can produce a `Newline` token.
    fn skip_whitespace_and_comments(&mut self) {
        loop {
            match self.peek() {
                Some(' ') | Some('\t') | Some('\r') => { self.advance(); }
                Some('#') => {
                    loop {
                        match self.peek() {
                            Some('\n') | None => break,
                            Some(_) => { self.advance(); }
                        }
                    }
                }
                Some('\n') => return,
                _ => return,
            }
        }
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
        self.advance(); // consume the opening quote
        let mut s = String::new();
        loop {
            match self.peek() {
                Some('"') => { self.advance(); return Ok(s); }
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

    fn peek(&self) -> Option<char> { self.chars.get(self.pos).copied() }

    fn advance(&mut self) -> Option<char> {
        let c = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        match c {
            '\n' => { self.line += 1; self.col = 1; }
            '\r' => {}
            _ => { self.col += 1; }
        }
        Some(c)
    }

    /// Returns `true` if the character *after* the current one is `expected`,
    /// without consuming anything.
    fn peek2(&self, expected: char) -> bool {
        self.chars.get(self.pos + 1).map_or(false, |&c| c == expected)
    }
}
