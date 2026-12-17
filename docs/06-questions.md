# 6. Talking with the computer 🙋

[← Previous](05-lists.md) · [Next lesson →](07-functions.md)

Until now, the computer only talked.
Now let **it listen** to you.

```text
name is input "What is your name? "
print "Hi " + name + "!"
```

```text
What is your name? Ada
Hi Ada!
```

`input` waits for you to type something and press **Enter**.
Whatever you type goes into the box.

You can also ask with no words:

```text
answer is input
```

---

## input always gives you text

Even if you type `5`, the computer sees `"5"` (text), not `5` (a number).

If you want to do math with it, use `int`:

```text
n is int(input "Pick a number: ")
print n + 1
```

```text
Pick a number: 7
8
```

> If you type words when the computer expects a number, it gets confused.
> That is fine. It will show an error, and you can try again.

---

## A tiny quiz

```text
score is 0

answer is input "What is 2 + 2? "
if answer is "4" then
    print "Yes! 🎉"
    score is score + 1
otherwise
    print "It is 4."
end

print "Your score: " + score
```

We compare with `"4"` because input gives text.

---

## A guessing game

The computer picks a secret number. You try to find it.

```text
secret is int(rand_range(1, 11))
guess is 0

while guess is not equal to secret then
    guess is int(input "Guess a number from 1 to 10: ")

    if guess is less than secret then
        print "Too small!"
    elif guess is greater than secret then
        print "Too big!"
    end
end

print "You got it! 🎉"
```

`rand_range(1, 11)` gives a random number from 1 up to (but not
including) 11.

---

## Your turn! ⭐

1. Ask for the user's favorite color and say something nice about it.
2. Ask for two numbers and print their sum.
3. Make a "fortune teller": ask a question, then print a random answer
   from a list.

```text
answers is ["Yes!", "No.", "Maybe…", "Ask again later."]
question is input "Ask me anything: "
print answers[int(rand_range(0, len(answers)))]
```

---

## Words you learned

| Word | What it means |
|------|---------------|
| `input` | ask the person and wait for typing |
| `int` | turn text into a whole number |
| `rand_range` | a random number |

[Next: Making your own commands →](07-functions.md)
