# BeCode (a.k.a. beginnercode)

**A beginner-friendly programming language written in Rust, with Python-inspired,
indentation-based syntax and built-in commands for making 2D games.**

- **Project home:** https://github.com/n1ckb4k/becode.git
- **Owner:** `n1ckb4k`
- **Repository:** `github.com/n1ckb4k/becode.git`
- **License:** MIT

## The idea

BeCode is designed to be the *first* language a new programmer ever learns.
The syntax is deliberately close to plain English — inspired by Python, but
even more like text:

- Indentation-based blocks (no braces, no `end` keywords required)
- `is` for assignment (`name is "Ada"`)
- Natural comparisons (`is equal to`, `is greater than`, `is less than`)
- `print` and `input` without required parentheses
- `define` for functions, `otherwise` instead of `else`

And because beginners often want to make games, BeCode ships with a complete
set of 2D game commands: open a window, draw shapes and text, show sprites,
read the keyboard and mouse, and play sounds.

```text
print "Hello, world!"

name is "Ada"
age is 12

if age is greater than or equal to 18 then
    print name + " is an adult"
otherwise
    print name + " is still learning"
end

for i from 1 to 5 then
    print "count " + str(i)
end

define add(a, b) then
    return a + b
end

print "2 + 3 = " + str(add(2, 3))
```

## New to programming?

Start with the kid-friendly book in [`docs/`](docs/README.md). It assumes no
experience at all, was written to be read aloud to a five-year-old, and comes
with runnable examples in [`examples/learning/`](examples/learning/).

For the complete (grown-up) reference, see [`LANGUAGE.md`](LANGUAGE.md).

## Installation

You need the Rust toolchain (`rustc` and `cargo`). Then:

```bash
# Option 1: install directly from GitHub
cargo install --git https://github.com/n1ckb4k/becode.git

# Option 2: clone and build locally
git clone https://github.com/n1ckb4k/becode.git
cd becode
cargo build --release
```

The binary is `target/release/becode` (or `target/debug/becode`). Copy it
anywhere on your `PATH`.

## Usage

Run a BeCode source file:

```bash
becode examples/hello.bc
```

Run a one-liner, or start the interactive prompt:

```bash
becode -e 'print "Hello!"'
becode            # interactive prompt (REPL)
```

Use `becode --help` for the full list of options.

## Making 2D games

BeCode's game commands are available when the project is built with the
`game` feature (this pulls in the `macroquad` crate from crates.io):

```bash
cargo run --features game -- examples/game.bc
```

A game script defines two callbacks that run every frame:

- `on_update(dt)` — move objects and read input (`dt` = seconds since last frame)
- `on_draw()` — draw everything

Example:

```text
window 400 300 "My Game"
ball_x is 200
ball_y is 150
ball_dx is 3
ball_dy is 2

define on_update(dt) then
    ball_x is ball_x + ball_dx
    ball_y is ball_y + ball_dy
    if ball_x is greater than 390 or ball_x is less than 10 then ball_dx is -ball_dx end
    if ball_y is greater than 290 or ball_y is less than 10 then ball_dy is -ball_dy end
end

define on_draw() then
    clear "black"
    draw_circle ball_x ball_y 20 "yellow"
end
```

See [`GAME_API.md`](GAME_API.md) for the complete list of game commands and
[`LANGUAGE.md`](LANGUAGE.md) for the full language reference.

## Project layout

```
becode/
├── Cargo.toml          # package manifest (features: core, game)
├── README.md           # this file
├── LICENSE             # MIT license
├── LANGUAGE.md         # complete language reference
├── GAME_API.md         # all 2D game commands
├── CONTRIBUTING.md     # how to contribute
├── src/                # the Rust implementation
│   ├── main.rs         # command-line runner
│   ├── lib.rs          # library exports
│   ├── lexer.rs        # tokenizer (with indentation tracking)
│   ├── parser.rs       # builds the AST
│   ├── ast.rs          # AST nodes
│   ├── value.rs        # runtime values and scopes
│   ├── error.rs        # error reporting
│   ├── interpreter.rs  # tree-walking interpreter
│   ├── builtins.rs     # core built-in functions
│   └── game.rs         # 2D game module (feature = "game")
├── tests/
│   └── language.rs     # end-to-end tests (run with `cargo test`)
└── examples/           # example .bc programs
    ├── hello.bc
    ├── guess.bc
    ├── test_features.bc
    ├── tour.bc
    └── game.bc
```

## Feature flags

| Feature | Default | Meaning |
|---------|---------|---------|
| `core`  | yes     | The language itself. Compiles offline. |
| `game`  | no      | Adds the 2D game commands via `macroquad`. Needs a network connection once to fetch `macroquad` from crates.io. |

```bash
cargo build                    # core language only
cargo build --features game    # include 2D game commands
```

## Documentation

- [`LANGUAGE.md`](LANGUAGE.md) — syntax, types, operators, statements, standard library
- [`GAME_API.md`](GAME_API.md) — every 2D game command, with examples
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — how to contribute to the project

## License

MIT. See [`LICENSE`](LICENSE).
