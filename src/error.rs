//! # Error reporting
//!
//! Every problem that can occur while lexing, parsing, or running a BeCode
//! program is represented by [`BeCodeError`]. Errors carry a human readable
//! message and, when available, the line and column where the problem was
//! found, so beginners can locate and fix the issue quickly.

use std::fmt;

/// A single location in a source file (1-based line and column).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// 1-based line number.
    pub line: usize,
    /// 1-based column number on that line.
    pub col: usize,
}

impl Span {
    pub fn new(line: usize, col: usize) -> Self {
        Self { line, col }
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}, column {}", self.line, self.col)
    }
}

/// All errors BeCode can produce.
#[derive(Debug, Clone)]
pub enum BeCodeError {
    /// The lexer found a character or sequence it does not understand.
    Lexical { message: String, span: Span },
    /// The parser found a sequence of tokens that is not valid BeCode.
    Parse { message: String, span: Span },
    /// A problem that only shows up while the program is running (for example
    /// an undefined variable or the wrong number of arguments).
    Runtime { message: String, span: Span },
    /// An I/O problem, such as being unable to read a source file.
    Io { message: String },
}

impl BeCodeError {
    /// Where the error happened, if it has a source location.
    pub fn span(&self) -> Option<Span> {
        match self {
            Self::Lexical { span, .. } | Self::Parse { span, .. } | Self::Runtime { span, .. } => {
                Some(*span)
            }
            Self::Io { .. } => None,
        }
    }

    /// Add the offending source line (with a caret under the column) to the
    /// message, so beginners can see exactly where to look.
    pub fn with_source(self, source: &str) -> Self {
        let Some(span) = self.span() else {
            return self;
        };
        let line_text = source
            .lines()
            .nth(span.line.saturating_sub(1))
            .unwrap_or("");
        if line_text.is_empty() {
            return self;
        }
        let caret = format!("{}^", " ".repeat(span.col.saturating_sub(1)));
        let suffix = format!("\n  {}\n  {}", line_text, caret);
        match self {
            Self::Lexical { message, span } => Self::Lexical {
                message: message + &suffix,
                span,
            },
            Self::Parse { message, span } => Self::Parse {
                message: message + &suffix,
                span,
            },
            Self::Runtime { message, span } => Self::Runtime {
                message: message + &suffix,
                span,
            },
            io => io,
        }
    }

    pub fn lexical(message: impl Into<String>, span: Span) -> Self {
        Self::Lexical {
            message: message.into(),
            span,
        }
    }
    pub fn parse(message: impl Into<String>, span: Span) -> Self {
        Self::Parse {
            message: message.into(),
            span,
        }
    }
    pub fn runtime(message: impl Into<String>, span: Span) -> Self {
        Self::Runtime {
            message: message.into(),
            span,
        }
    }
    pub fn io(message: impl Into<String>) -> Self {
        Self::Io {
            message: message.into(),
        }
    }
}

impl fmt::Display for BeCodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lexical { message, span } => write!(f, "lexical error at {}: {}", span, message),
            Self::Parse { message, span } => write!(f, "parse error at {}: {}", span, message),
            Self::Runtime { message, span } => write!(f, "runtime error at {}: {}", span, message),
            Self::Io { message } => write!(f, "io error: {}", message),
        }
    }
}

impl std::error::Error for BeCodeError {}
