//! # BeCode (a.k.a. beginnercode)
//!
//! BeCode is a small, human-readable programming language implemented as a
//! tree-walking interpreter in Rust. Its syntax is deliberately close to plain
//! English — inspired by Python, but even more like text:
//!
//! - Indentation-based blocks (no braces, no `end` keywords)
//! - `is` for assignment (`name is "Ada"`)
//! - Natural comparisons (`is equal to`, `is greater than`, `is less than`)
//! - `print` and `input` without required parentheses
//! - `define` for functions, `otherwise` instead of `else`
//!
//! It ships with a complete set of built-in commands for making 2D games:
//! windows, shapes, text, sprites, keyboard/mouse input, and sound.
//!
//! ## Project home
//!
//! https://github.com/n1ckb4k/becode.git
//!
//! ## Crate layout
//!
//! - [`lexer`] — turns source text into tokens (with INDENT/DEDENT tracking).
//! - [`parser`] — turns tokens into an abstract syntax tree.
//! - [`ast`] — the AST node types ([`Stmt`] and [`Expr`]).
//! - [`value`] — runtime values ([`Value`]) and scopes ([`Env`]).
//! - [`error`] — error reporting ([`BeCodeError`]) with source locations.
//! - [`interpreter`] — the tree-walking interpreter ([`Interpreter`]).
//! - [`builtins`] — core built-in functions.
//! - [`game`] — the 2D game module (only with `feature = "game"`).
//!
//! ## Feature flags
//!
//! - `core` (on by default): the language itself. Compiles offline.
//! - `game`: adds the 2D game commands via the `macroquad` crate. Requires a
//!   network connection the first time you build so crates.io can be fetched.

pub mod ast;
pub mod builtins;
pub mod error;

#[cfg(feature = "game")]
pub mod game;

pub mod interpreter;
pub mod lexer;
pub mod parser;
pub mod value;

pub use error::BeCodeError;
pub use interpreter::Interpreter;
pub use value::Value;
