# Contributing to BeCode

Thanks for wanting to help make BeCode better! This project lives at
https://github.com/n1ckb4k/becode.git under the `n1ckb4k` account.

## How to contribute

1. Fork the repository on GitHub.
2. Create a branch for your change: `git checkout -b my-improvement`.
3. Make your change and test it (`cargo build`, `cargo build --features game`,
   run the examples).
4. Commit with a clear message.
5. Push your branch and open a pull request against `n1ckb4k/becode.git`.

## Project structure

- `src/lexer.rs` — turns source text into tokens (with INDENT/DEDENT tracking for indentation-based blocks).
- `src/parser.rs` — turns tokens into an AST.
- `src/ast.rs` — AST node types.
- `src/value.rs` — runtime values and scopes.
- `src/error.rs` — error reporting with source locations.
- `src/interpreter.rs` — the tree-walking interpreter.
- `src/builtins.rs` — core built-in functions.
- `src/game.rs` — 2D game commands (feature `game`).
- `src/main.rs` — command-line runner.

## Coding style

- Follow standard Rust formatting (`cargo fmt`).
- Document every public item with doc comments (`///`).
- Keep the language beginner-friendly: prefer clear error messages over
  clever code.
- New features should come with an example in `examples/` and a section in
  `LANGUAGE.md` or `GAME_API.md`.

## Testing

```bash
cargo build                 # core language
cargo build --features game # include game commands
cargo test                  # end-to-end language tests
cargo run -- examples/hello.bc
```

New language features should come with a test in `tests/language.rs`.

## License

By contributing, you agree your contributions are licensed under the MIT
license (`LICENSE`).
