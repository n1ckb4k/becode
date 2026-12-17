# 7. Making your own commands 🛠️

[← Previous](06-questions.md) · [Next lesson →](08-mistakes.md)

You know `print`, `input`, `len`… These are commands that already exist.

Now **you** will make one.

```text
define cheer(name) then
    print "Hooray for " + name + "!"
end

cheer "Ada"
cheer "Alan"
```

```text
Hooray for Ada!
Hooray for Alan!
```

Read `define cheer(name)` like this:

> Make a new command called **cheer**.
> It needs **one thing** from you. We will call that thing **name**.

Write it once. Use it many times. That is the whole idea.

---

## Giving an answer back: `return`

Some commands give you something back.

```text
define double(n) then
    return n * 2
end

print double(5)
```

```text
10
```

`return` means: **"here is the answer, I'm done."**

```text
define add(a, b) then
    return a + b
end

print add(2, 3)
```

```text
5
```

Two things go in (`a` and `b`). One thing comes out.

---

## A command that uses another command

```text
define shout(word) then
    print upper(word) + "!!!"
end

shout "hello"
```

```text
HELLO!!!
```

---

## A command that calls itself

This is called **recursion**. It sounds fancy. It just means a command
that uses itself.

```text
define countdown(n) then
    if n is greater than 0 then
        print n
        countdown(n - 1)
    end
end

countdown(5)
```

```text
5
4
3
2
1
```

Each time, `n` gets smaller, so it stops at 0.

> A command that calls itself forever would never stop.
> BeCode stops it after many tries and shows an error.

---

## Your turn! ⭐

1. Make `shout(word)` that prints `upper(word) + "!!!"`.
2. Make `is_even(n)` that returns `true` or `false`:

```text
define is_even(n) then
    return n % 2 is 0
end

print is_even(4)
print is_even(7)
```

3. Make `greet(name)` and call it for each name in a list.

---

## Words you learned

| Word | What it means |
|------|---------------|
| `define` | make a new command |
| function | another name for a command you made |
| parameter | the thing you hand to a function (`name`, `n`) |
| call | use the function |
| `return` | give an answer back |
| recursion | a function that uses itself |

[Next: Mistakes are okay →](08-mistakes.md)
