# 3. Making choices 🤔

[← Previous](02-boxes.md) · [Next lesson →](04-loops.md)

Sometimes you want the computer to do something **only if** something is
true.

```text
age is 5

if age is greater than 3 then
    print "You are big!"
end
```

```text
You are big!
```

Let's read it like a sentence:

> **If** age is greater than 3, **then** say "You are big!".

---

## The lines inside are pushed in

```text
if age is greater than 3 then
    print "You are big!"
end
```

See the `print` line? It starts a little to the right, with **4 spaces**.

That is called **indentation** (say: in-den-TAY-shun).
It means: *"this line belongs to the `if` above it"*.

The `end` says: *"the `if` stops here"*.

> Use spaces, not the Tab key. BeCode likes spaces.

---

## Otherwise…

What if the answer is no? Use **`otherwise`**.

```text
age is 2

if age is greater than 3 then
    print "You are big!"
otherwise
    print "You are little!"
end
```

```text
You are little!
```

`otherwise` means **"if not, do this instead"**.

---

## Many choices with `elif`

`elif` means "else, if…".

```text
score is 85

if score is greater than 90 then
    print "Wow!"
elif score is greater than 70 then
    print "Good job!"
else
    print "Keep trying!"
end
```

```text
Good job!
```

The computer checks from top to bottom and stops at the first one that is
true.

---

## How to compare things

| You can write | Means |
|---------------|-------|
| `a is b` | a is the same as b |
| `a is equal to b` | a is the same as b |
| `a is not equal to b` | a is not the same as b |
| `a is greater than b` | a is bigger than b |
| `a is less than b` | a is smaller than b |
| `a is greater than or equal to b` | a is bigger, or the same |
| `a is less than or equal to b` | a is smaller, or the same |

You can also use the short symbols: `==`, `!=`, `>`, `<`, `>=`, `<=`.

```text
print 5 > 3
```

```text
true
```

`true` means yes. `false` means no.

---

## And, or, not

```text
age is 7

if age is greater than 5 and age is less than 10 then
    print "Just right!"
end
```

- `and` means **both** must be true.
- `or` means **at least one** must be true.
- `not` flips it: `not true` is `false`.

---

## One line is okay too

If you want, you can write it all on one line:

```text
if age is 5 then print "five!" otherwise print "not five" end
```

For now, the tall way with `end` is easier to read.

---

## Your turn! ⭐

1. Make a box `age` with your age.
2. If age is greater than 6, say `"I am at school"`.
3. Otherwise say `"I am at home"`.
4. Make a secret password:

```text
secret is "banana"
guess is "apple"

if guess is secret then
    print "You may come in!"
otherwise
    print "Go away!"
end
```

Try changing `guess` to `"banana"`.

---

## Words you learned

| Word | What it means |
|------|---------------|
| `if` | do something only when something is true |
| `then` | the end of the question |
| `otherwise` | if not |
| `elif` | else, if… |
| `end` | the choice is over |
| indentation | pushing lines right with spaces |
| `true` / `false` | yes / no |

[Next: Doing things again and again →](04-loops.md)
