# 5. Lists: a box with many things 📚

[← Previous](04-loops.md) · [Next lesson →](06-questions.md)

A list is like a train with many cars.
Each car holds one thing.

```text
animals is ["cat", "dog", "bird"]
print animals
```

```text
[cat, dog, bird]
```

The square brackets `[ ]` make the list.
Commas separate the things inside.

---

## Getting one thing out

```text
print animals[0]
```

```text
cat
```

Why `0` and not `1`? Because computers start counting at **0**.
It is a little strange, but you get used to it.

```text
print animals[0]   # cat
print animals[1]   # dog
print animals[2]   # bird
```

You can count from the end with a minus sign:

```text
print animals[-1]  # bird (the last one)
```

---

## Changing one thing

```text
animals[1] is "wolf"
print animals
```

```text
[cat, wolf, bird]
```

---

## Walking through the whole list

```text
for animal in animals then
    print "I like " + animal + "s"
end
```

```text
I like cats
I like wolfs
I like birds
```

(`for animal in ...` gives you one item at a time.
We used this in [lesson 4](04-loops.md) too.)

---

## Helpful list tools

```text
nums is [3, 1, 2]

print len(nums)      # 3      how many
print sort(nums)     # [1, 2, 3]
print reverse(nums)  # [2, 1, 3]
print sum(nums)      # 6      add them all

nums is append(nums, 4)
print nums           # [3, 1, 2, 4]
```

`append` gives you a **new** list with one more thing on the end.
It does not change the old one, so you put the new one back in the box.

```text
print contains(nums, 2)  # true
```

`range` makes a list of numbers, which is handy in a loop:

```text
print range(0, 5)   # [0, 1, 2, 3, 4]
```

---

## Text is a little like a list of letters

```text
word is "cat"
print word[0]   # c
print len(word) # 3
```

---

## Your turn! ⭐

1. Make a list of your three favorite foods.
2. Print the first one and the last one.
3. Print each one with `for food in foods then ...`.
4. Make a list of numbers and print their total with `sum`.

---

## Words you learned

| Word | What it means |
|------|---------------|
| list | many things in one box |
| index | the number of a spot in the list (starts at 0) |
| `len` | how many things |
| `append` | add one thing to the end |

[Next: Talking with the computer →](06-questions.md)
