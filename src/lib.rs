//! # BeCode (a.k.a. beginnercode)
//!
//! BeCode is a small, human-readable programming language implemented as a
//! tree-walking interpreter in Rust. Its goal is to be the first language a
//! new programmer ever learns: the syntax is deliberately close to plain
//! English, and it ships with a complete set of built-in commands for making
//! 2D games (windows, shapes, text, sprites, keyboard/mouse input, and sound).
//!
//! ## Project home
//!
//! https://github.com/n1ckb4k/becode.git
//!
//! ## Crate layout
//!
//! - [`lexer`] — turns source text into tokens.
//! - [`parser`] — turns tokens into an abstract syntax tree.
//! - [`ast`] — the AST node types ([`Stmt`] and [`Expr`]).
//! - [`value`] — runtime values ([`Value`]) and scopes ([`Env`]).
//! - [`error`] — error reporting ([`BeCodeError`]) with source locations.
//! - [`interpreter`] — the tree-walking interpreter ([`Interpreter`]).
//! - [`builtins`] — core and game built-in functions.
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
pub mod interpreter;
pub mod lexer;
pub mod parser;
pub mod value;

#[cfg(feature = "game")]
pub mod game;

pub use error::BeCodeError;
pub use interpreter::Interpreter;
pub use value::Value;
