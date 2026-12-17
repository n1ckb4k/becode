# 4. Doing things again and again 🔁

[← Previous](03-choices.md) · [Next lesson →](05-lists.md)

Computers never get tired. They love to repeat things.

---

## `for`: count from one number to another

```text
for i from 1 to 5 then
    print i
end
```

```text
1
2
3
4
5
```

`i` is a box. Each turn, the box gets the next number: 1, then 2, then 3…

You can use any name instead of `i`:

```text
for turn from 1 to 3 then
    print "star ⭐"
end
```

```text
star ⭐
star ⭐
star ⭐
```

---

## Going backward and skipping

```text
for i from 10 to 1 step -2 then
    print i
end
```

```text
10
8
6
4
2
```

`step -2` means "go down by 2 each time".
The normal step is `1`.

> A step of `0` is an error: the computer would never move!

---

## `while`: keep going while something is true

```text
n is 0

while n is less than 3 then
    print n
    n is n + 1
end
```

```text
0
1
2
```

Read it as: **while** n is less than 3, **do this**.

> ⚠️ Something inside the `while` must change, or it goes on forever!
> BeCode is kind and stops after a very long time with an error.

---

## `break`: stop right now

```text
for i from 1 to 100 then
    if i is 5 then break end
    print i
end
```

```text
1
2
3
4
```

`break` jumps out of the loop, like jumping off a train at your stop.

---

## `continue`: skip this turn

```text
for i from 1 to 5 then
    if i is 3 then continue end
    print i
end
```

```text
1
2
4
5
```

`continue` says: "skip the rest of this turn, go to the next one."

---

## Your turn! ⭐

1. Count from 1 to 10.
2. Count down from 10 to 1, then say `"Lift off! 🚀"`.
3. Print only the **even** numbers from 1 to 10.
   (Hint: `if i % 2 is 0 then print i end`.)
4. Draw a triangle of stars. This one uses a loop inside a loop:

```text
for row from 1 to 4 then
    line is ""
    for star from 1 to row then
        line is line + "⭐"
    end
    print line
end
```

```text
⭐
⭐⭐
⭐⭐⭐
⭐⭐⭐⭐
```

Row 1 gets 1 star, row 2 gets 2 stars… The inside loop builds the line,
and the outside loop repeats it.

---

## Words you learned

| Word | What it means |
|------|---------------|
| loop | something that repeats |
| `for` | repeat a certain number of times |
| `while` | repeat while something is true |
| `step` | how much to move each turn |
| `break` | stop the loop now |
| `continue` | skip to the next turn |

[Next: Lists →](05-lists.md)
