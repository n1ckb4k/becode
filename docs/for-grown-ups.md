# Guide for grown-ups 👩‍👦

[← Start of the book](README.md)

This little book teaches BeCode to a child who has never written a line of
code. It works best read aloud with a five- to eight-year-old.

You do **not** need to be a programmer. If you can read a recipe, you can do
this.

---

## What this book is trying to do

- Show that code is just **careful words**, not magic.
- Let the child **predict, try, and see** instead of memorizing.
- Make mistakes feel normal and interesting.
- Keep every idea tied to something that happens on screen.

No quizzes. No grades. No "hurry up".

---

## Setting up (5 minutes, once)

You need [Rust](https://rustup.rs). Then, in the project folder:

```bash
cargo build --release
```

The program is `target/release/becode` (or `becode.exe` on Windows).
You can also install it:

```bash
cargo install --path .
```

Run any lesson file:

```bash
becode examples/learning/01_hello.bc
```

The game lesson needs the `game` feature:

```bash
cargo run --features game -- examples/learning/09_game.bc
```

> **Windows note:** if your user folder has non-English characters in its
> name, some linkers get confused. Building from a folder with a plain
> ASCII path (and a plain target directory) avoids it.

---

## How to read a lesson together

1. **Look at the picture first.** Read the title and the first sentence.
2. **Read the code out loud.** "print … Hello …"
3. **Ask: what do you think will happen?** No wrong answers.
4. **Run it.** Or type it together.
5. **Look at the output.** Were they right? High five either way.
6. **Change one thing.** A color, a word, a number. Run it again.
7. **Do the "Your turn" part.** Then stop for the day.

Ten to fifteen minutes is plenty. Short and happy beats long and tired.

---

## Typing, when the child is five

Many five-year-olds cannot type yet, and that's fine.

- Let the child **point** at what to change.
- Let them **press Enter** to run.
- Let them type just the fun parts: a name, a color, a number.
- Read code line by line while your finger follows along.

If they can type, let them. Slow is fine. Typos are lessons.

---

## When something doesn't work

The error message is a friend, not a scolding. Read it together:

> "runtime error at line 3, column 11: unknown variable 'namee'"

- "Line 3… let's count to the third line."
- "Unknown variable… what box did we forget?"
- "It says namee. Did we mean name?"

Then change **one** thing and run again. This habit is the real skill.

Common ones are explained in [lesson 8](08-mistakes.md).

---

## What each lesson teaches

| Lesson | Idea |
|--------|------|
| [1](01-hello.md) | A program is instructions; `print` |
| [2](02-boxes.md) | Variables (boxes), text, numbers, math |
| [3](03-choices.md) | `if` / `otherwise` / `elif`, comparisons, indentation |
| [4](04-loops.md) | `for`, `while`, `break`, `continue` |
| [5](05-lists.md) | Lists, indexes, `for … in`, list helpers |
| [6](06-questions.md) | `input`, `int`, a quiz and a guessing game |
| [7](07-functions.md) | `define`, parameters, `return`, recursion |
| [8](08-mistakes.md) | Errors, debugging, resilience |
| [9](09-games.md) | Drawing and game loops with the game feature |

---

## Questions to ask (instead of "do you understand?")

- "What do you think this line does?"
- "What would happen if we changed this number to 100?"
- "Why did the computer say line 2?"
- "Which line is the computer complaining about?"
- "Can you make it do something silly?"

---

## If the child gets bored

- Make it silly: print a hundred "ha", draw a giant circle, ask for the
  worst pizza topping.
- Let them boss you around: they say what to change, you type it.
- Stop for the day. Come back tomorrow. It keeps.

---

## Want the full language?

The complete reference (for you, not the child) is
[`LANGUAGE.md`](../LANGUAGE.md), and the game commands are in
[`GAME_API.md`](../GAME_API.md). The kid version is deliberately smaller and
kinder.

Happy coding. 🐝
