# Learning examples

These files go with the lessons in [`docs/`](../../docs/README.md).

| File | Lesson |
|------|--------|
| `01_hello.bc` | [Make the computer talk](../../docs/01-hello.md) |
| `02_boxes.bc` | [Boxes that hold things](../../docs/02-boxes.md) |
| `03_choices.bc` | [Making choices](../../docs/03-choices.md) |
| `04_loops.bc` | [Doing things again and again](../../docs/04-loops.md) |
| `05_lists.bc` | [Lists](../../docs/05-lists.md) |
| `06_questions.bc` | [Talking with the computer](../../docs/06-questions.md) |
| `07_functions.bc` | [Making your own commands](../../docs/07-functions.md) |
| `08_mistakes.bc` | [Mistakes are okay](../../docs/08-mistakes.md) |
| `09_game.bc` | [Making games](../../docs/09-games.md) |

Run one like this:

```bash
becode examples/learning/01_hello.bc
```

The game file needs the game feature:

```bash
cargo run --features game -- examples/learning/09_game.bc
```
