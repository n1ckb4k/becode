# 8. Mistakes are okay 🐞

[← Previous](07-functions.md) · [Next lesson →](09-games.md)

Everyone makes mistakes. Grown-up programmers make them all day.

A mistake in a program is called a **bug**.
Finding and fixing it is called **debugging**.
It is like being a detective. 🔍

---

## The computer tells you where to look

When something is wrong, BeCode stops and shows a message:

```text
runtime error at line 3, column 11: unknown variable 'namee'
```

Read it in pieces:

- **line 3** → look at line 3.
- **column 11** → about 11 letters in.
- **unknown variable 'namee'** → "I don't know a box called namee."

Ah! Maybe you meant `name`.

---

## The mistake messages you will meet

### 1. A missing quote mark

```text
print "Hello
```

```text
lexical error at line 1, column 7: unterminated string
```

**Unterminated** means "the jacket never closed".
Fix: add the closing `"`.

```text
print "Hello"
```

---

### 2. A line that is not pushed in

```text
if 1 is less than 2 then
print "yes"
end
```

```text
parse error at line 2, column 1: expected token Indent
```

**Indent** means "push the line in with spaces".
Fix: put 4 spaces before `print`.

```text
if 1 is less than 2 then
    print "yes"
end
```

> Use the **space** bar, not the Tab key.

---

### 3. A box that does not exist

```text
print my_name
```

```text
runtime error at line 1, column 7: unknown variable 'my_name'
```

Fix: make the box first.

```text
my_name is "Ada"
print my_name
```

---

### 4. Asking for something that is not there

```text
nums is [1, 2, 3]
print nums[10]
```

```text
runtime error at line 2, column 7: index 10 is out of range (length is 3)
```

The list has 3 things, at spots 0, 1 and 2. There is no spot 10.

---

### 5. Sharing by zero

```text
print 5 / 0
```

```text
runtime error at line 1, column 7: division by zero
```

You cannot split 5 cookies among 0 friends. 🍪

---

### 6. A missing `then`

```text
if true
    print "yes"
end
```

```text
parse error at line 2, column 1: expected keyword 'then'
```

Fix: `if true then`.

---

## How to fix a bug (the detective steps)

1. **Read the line number.** Go to that line.
2. **Say the line out loud.** Sometimes your mouth sees it.
3. **Change one thing only.** Then run it again.
4. **Still stuck?** Explain the code to a toy, a pet, or a grown-up.
   (This really works. It is called "rubber duck debugging".) 🦆
5. **Ask for help.** That is what grown-ups are for.

---

## You cannot break the computer

Running a program cannot hurt the computer.
The worst that happens is a message like the ones above.

The only thing to watch out for is a loop that never stops.
BeCode stops it for you after a very long time.

---

## Your turn! ⭐

Each of these has one mistake. Run it, read the message, and fix it.

```text
print "I am learning
```

```text
age is 5
if age is greater than 3 then
print "big"
end
```

```text
color is "red"
print colour
```

---

## Words you learned

| Word | What it means |
|------|---------------|
| bug | a mistake in a program |
| debug | find and fix a mistake |
| error message | the computer's note about what went wrong |
| line / column | where to look in the file |

[Next: Making games →](09-games.md)
