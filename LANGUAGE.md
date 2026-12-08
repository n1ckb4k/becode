# BeCode language reference

This document describes the BeCode programming language in full. BeCode is
dynamically typed (you never write `int` or `str` when declaring a variable),
case-sensitive, and uses indentation for blocks (like Python). No semicolons,
no braces, no `end` keywords required.

See [`GAME_API.md`](GAME_API.md) for the 2D game commands.

## Contents

1. [Comments](#comments)
2. [Values and types](#values-and-types)
3. [Variables](#variables)
4. [Operators](#operators)
5. [Text (strings)](#text-strings)
6. [Printing and input](#printing-and-input)
7. [Type conversion](#type-conversion)
8. [Lists](#lists)
9. [Truthiness](#truthiness)
10. [If / otherwise](#if--otherwise)
11. [For loops](#for-loops)
12. [While loops](#while-loops)
13. [Functions](#functions)
14. [Return](#return)
15. [Standard library](#standard-library)
16. [Errors](#errors)

---

## Comments

A comment starts with `#` and runs to the end of the line. Comments are
ignored by the interpreter.

```text
# This is a comment.
print "Hello"   # This part is also a comment.
```

---

## Values and types

BeCode has six kinds of values:

| Type | Examples | Description |
|------|----------|-------------|
| Number | `0`, `42`, `3.14`, `-7` | Integers and decimals (all numbers are 64-bit floats). |
| Text | `"hello"`, `"BeCode"` | A string of characters, enclosed in double quotes. |
| Boolean | `true`, `false` | Logical values. |
| Null | `null` | The absence of a value. |
| List | `[1, 2, 3]`, `["a", "b"]` | An ordered list of values. |
| Function | `define ... then ...` | A reusable block of code. |

Inside a text string you can use these escape sequences:

- `\n` — new line
- `\t` — tab
- `\"` — double quote
- `\\` — backslash

---

## Variables

You create a variable by assigning to it with `is` (or `=`). You never
declare its type.

```text
name is "Ada"
age is 30
score is 0
pi is 3.14159
```

A variable holds whatever value you last assigned to it, and its type can
change over time:

```text
x is 10        # x is a number
x is "hello"   # now x is text
```

To read a variable, just use its name:

```text
print name
print age + 1
```

Using a variable before assigning to it is a runtime error:

```text
print mystery   # runtime error: unknown variable 'mystery'
```

---

## Operators

BeCode supports the usual arithmetic and comparison operators. They work on
numbers (and `+` also joins text).

| Operator | Meaning | Example |
|----------|---------|---------|
| `+` | add / join text | `2 + 3`, `"hi" + " there"` |
| `-` | subtract / negate | `10 - 3`, `-x` |
| `*` | multiply | `4 * 5` |
| `/` | divide | `10 / 2` |
| `%` | remainder | `10 % 3` |
| `**` | power | `2 ** 3` (equals 8) |
| `==` | equal | `a == b` |
| `!=` | not equal | `a != b` |
| `<` | less than | `a < b` |
| `>` | greater than | `a > b` |
| `<=` | less than or equal | `a <= b` |
| `>=` | greater than or equal | `a >= b` |
| `and` | logical and | `a and b` |
| `or` | logical or | `a or b` |
| `not` | logical not | `not a` |

Natural-language comparisons (use `is`):

| Phrase | Meaning | Example |
|--------|---------|---------|
| `is equal to` | `==` | `a is equal to b` |
| `is not equal to` | `!=` | `a is not equal to b` |
| `is greater than` | `>` | `a is greater than b` |
| `is less than` | `<` | `a is less than b` |
| `is greater than or equal to` | `>=` | `a is greater than or equal to b` |
| `is less than or equal to` | `<=` | `a is less than or equal to b` |

Operator precedence (highest first):

1. `**` (right associative), `-` / `not` (unary)
2. `*`, `/`, `%`
3. `+`, `-`
4. `<`, `>`, `<=`, `>=`, `==`, `!=`, `is ...`
5. `and`
6. `or`

Use parentheses `()` to force an order.

---

## Text (strings)

Text values are enclosed in double quotes. The `+` operator joins text:

```text
greeting is "Hello, " + name + "!"
print greeting
```

You can turn any value into text with `str(...)`:

```text
print "Your score is " + str(score)
```

---

## Printing and input

### `print ...`

Print one or more values to the screen, separated by spaces:

```text
print "Hello"
print "The answer is" 42
print name "is" age "years old"
```

### `input [prompt]`

Read a line of text from the keyboard. `input` always returns text.

```text
name is input "What is your name? "
print "Hello, " + name + "!"
```

You can also call `input` without a prompt:

```text
answer is input
```

---

## Type conversion

| Function | What it does | Example |
|----------|--------------|---------|
| `int(x)` | Turn `x` into a whole number | `int("42")`, `int(3.9)` |
| `float(x)` | Turn `x` into a decimal | `float(3)` |
| `str(x)` | Turn `x` into text | `str(42)` |
| `bool(x)` | Turn `x` into true/false | `bool(0)` → `false` |

Only `null` and `false` convert to `false`; everything else converts to
`true`.

---

## Lists

A list is an ordered collection of values in square brackets:

```text
numbers is [1, 2, 3, 4, 5]
words is ["cat", "dog", "mouse"]
mixed is [1, "two", true, null]
```

Use `len(list)` to get how many items it has. Lists can be joined with `+`
and compared with `==`.

---

## Truthiness

Every value is either truthy or falsy:

| Falsy | Truthy |
|-------|--------|
| `null` | everything else |
| `false` | all numbers (even `0`), all text (even `""`), all lists, all functions |

This means `if 0 then` runs the body (because `0` is truthy in BeCode).
If you want to check for zero, write `if x is equal to 0 then`.

---

## If / otherwise

```text
if age is greater than or equal to 18 then
    print "Adult"
otherwise
    print "Minor"
end
```

Rules:

- The condition goes right after `if`.
- `then` ends the condition line.
- The body follows, indented (indentation is required for blocks).
- `otherwise` is optional and goes at the same indentation level as `if`.
- `end` is optional — blocks are terminated by indentation (dedent).
- You can nest `if` inside `otherwise`.

```text
if score is greater than 90 then
    print "Great job!"
otherwise
    if score is greater than 70 then
        print "Good effort."
    otherwise
        print "Keep practicing!"
    end
end
```

---

## For loops

Count from a starting number to an ending number:

```text
for i from 1 to 5 then
    print i
end
# prints 1 2 3 4 5

for i from 2 to 10 step 2 then
    print i
end
# prints 2 4 6 8 10

for i from 10 to 1 step -1 then
    print i
end
# prints 10 9 8 ... 1
```

Rules:

- `for variable from start to end [step n] then ...`
- `then` is required after the range.
- Optional `step n` (default `1`). A negative `step` counts down.
- The loop variable exists only inside the loop.

Safety: a `for` loop is capped at 10 million iterations to prevent an
accidental infinite loop from freezing your computer.

---

## While loops

Repeat while a condition is true:

```text
x is 1
while x is less than or equal to 5 then
    print x
    x is x + 1
end
```

The condition is checked *before* each iteration. Like `for`, a `while`
loop is capped at 10 million iterations.

---

## Functions

Define a reusable piece of code:

```text
define add(a, b) then
    return a + b
end

print add(3, 4)   # prints 7
```

Rules:

- `define name(param1, param2, ...) then ... end`
- `then` is required after the parameter list.
- Parameters are local to the function.
- A function can call other functions, including itself (recursion).
- Functions can be passed around like any other value.

Calling a function with the wrong number of arguments is a runtime error.

---

## Return

`return` ends a function and gives back a value:

```text
define double(x) then
    return x * 2
end
```

If a function reaches `end` without `return`, it produces `null`.

```text
define greet(name) then
    print "Hello, " + name
end
# greet(...) produces null
```

`return` with no value is the same as `return null`.

---

## Standard library

| Function | Description |
|----------|-------------|
| `print ...` | Print values to the screen. |
| `input [prompt]` | Read text from the keyboard. |
| `int(x)` | Convert to a whole number. |
| `float(x)` | Convert to a decimal number. |
| `str(x)` | Convert to text. |
| `bool(x)` | Convert to true/false. |
| `len(x)` | Length of text or a list. |
| `type(x)` | The type name as text (`"number"`, `"text"`, ...). |
| `abs(x)` | Absolute value of a number. |
| `max(a, b)` | The larger of two numbers. |
| `min(a, b)` | The smaller of two numbers. |
| `round(x)` | Round to the nearest whole number. |
| `floor(x)` | Round down. |
| `ceil(x)` | Round up. |
| `sqrt(x)` | Square root (x must be >= 0). |
| `pow(a, b)` | `a` raised to the power `b`. |
| `rand()` | A random number from 0 (inclusive) to 1 (exclusive). |
| `rand_range(a, b)` | A random number between `a` and `b`. |

---

## Errors

BeCode reports three kinds of errors, each with a message and (when known)
the line and column:

- **Lexical error** — the source contains a character BeCode doesn't
  understand (for example an unterminated string or a tab for indentation).
- **Parse error** — the source is not valid BeCode grammar.
- **Runtime error** — the program is valid but something goes wrong while it
  runs (unknown variable, wrong argument count, division by zero, ...).

Example:

```text
runtime error at line 4, column 10: unknown variable 'namee'
```

When an error occurs, the interpreter stops and prints the message to the
terminal.
