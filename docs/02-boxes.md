# 2. Boxes that hold things 📦

[← Previous](01-hello.md) · [Next lesson →](03-choices.md)

Imagine a box with a label on it.
You can put something in the box.
Later, you can look inside.

```text
name is "Ada"
print name
```

```text
Ada
```

The word **`is`** means **"put this in the box"**.

Grown-ups call the box a **variable**.
You can just call it a box. 📦

---

## You can change what is in the box

```text
color is "red"
print color

color is "blue"
print color
```

```text
red
blue
```

The box is still called `color`.
But now it holds something new.

---

## Boxes can hold numbers

```text
age is 5
print age
print age + 1
```

```text
5
6
```

`+` adds numbers.

```text
print 10 - 3
print 4 * 2
print 10 / 2
```

```text
7
8
5
```

| Symbol | Means |
|--------|-------|
| `+` | plus |
| `-` | minus |
| `*` | times |
| `/` | share / divide |
| `%` | the leftover after dividing |
| `**` | power (2 ** 3 is 2 × 2 × 2 = 8) |

---

## Text can hug text

```text
name is "Ada"
print "Hello, " + name + "!"
```

```text
Hello, Ada!
```

The `+` glues text together.

It even works with numbers:

```text
age is 5
print "I am " + age + " years old"
```

```text
I am 5 years old
```

---

## Math follows an order

```text
print 2 + 3 * 4
print (2 + 3) * 4
```

```text
14
20
```

Times happens before plus.
Parentheses `( )` say: "do this part first".

---

## Little notes for humans

A line that starts with `#` is a note.
The computer **ignores** it. It is just for people.

```text
# This is a note. The computer will not say it.
print "This is said out loud"
```

---

## Your turn! ⭐

1. Make a box called `pet` and put your pet's name in it.
2. Say: `"My pet is " + pet`.
3. Make a box called `snack` with a number in it.
4. Change the number. Print it again.

---

## Words you learned

| Word | What it means |
|------|---------------|
| variable / box | a name that holds a value |
| value | the thing inside the box |
| `is` | put this in the box (at the start of a line) |
| `#` | a note for humans |

[Next: Making choices →](03-choices.md)
