# BeCode (a.k.a. beginnercode)

**A beginner-friendly programming language, written in Rust, with built-in
commands for making 2D games.**

- **Project home:** https://github.com/n1ckb4k/becode.git
- **Owner:** `n1ckb4k`
- **Repository:** `github.com/n1ckb4k/becode.git`
- **License:** MIT

## The idea

BeCode is designed to be the *first* language a new programmer ever learns.
The syntax is deliberately close to plain English, there are no semicolons,
no curly braces, and no types to declare. At the same time it is a real
language: variables, conditionals, loops, functions, lists, and a standard
library.

And because beginners often want to make games, BeCode ships with a complete
set of 2D game commands: open a window, draw shapes and text, show sprites,
read the keyboard and mouse, and play sounds.

```text
print("Hello, world!")

name = "Ada"
age = 12

if age >= 18 then
    print(name + " is an adult")
else
    print(name + " is still learning")
end

for i = 1 to 5 then
    print("count " + str(i))
end

def add(a, b) then
    return a + b
end

print("2 + 3 = " + str(add(2, 3)))
```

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

The binary is `target/release/becode` (or `target/debug/becode` for a debug
build). You can copy it anywhere on your `PATH`.

## Usage

Run a BeCode source file:

```bash
becode examples/hello.bc
```

## Making 2D games

BeCode's game commands are available when the project is built with the
`game` feature (this pulls in the `macroquad` crate from crates.io):

```bash
cargo run --features game -- examples/game.bc
```

A game script defines two callbacks that run every frame:

- `on_update(dt)` — move objects and read input (`dt` = seconds since last
  frame)
- `on_draw()` — draw everything

Example:

```text
window 400 300 "My Game"
ball_x = 200
ball_y = 150
ball_dx = 3
ball_dy = 2

def on_update(dt) then
    ball_x = ball_x + ball_dx
    ball_y = ball_y + ball_dy
    if ball_x > 390 or ball_x < 10 then ball_dx = -ball_dx end
    if ball_y > 290 or ball_y < 10 then ball_dy = -ball_dy end
end

def on_draw() then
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
│   ├── lexer.rs        # tokenizer
│   ├── parser.rs       # builds the AST
│   ├── ast.rs          # AST nodes
│   ├── value.rs        # runtime values and scopes
│   ├── error.rs        # error reporting
│   ├── interpreter.rs  # tree-walking interpreter
│   ├── builtins.rs     # core built-in functions
│   └── game.rs         # 2D game module (feature = "game")
└── examples/           # example .bc programs
    ├── hello.bc
    ├── guess.bc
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
