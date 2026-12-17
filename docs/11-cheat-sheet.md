# The cheat sheet 📝

[← Word list](10-words.md) · [Grown-ups](for-grown-ups.md)

A short reminder of everything. Print it and keep it near you.

---

## Saying things

```text
print "Hello!"
print 42
print name "is" age
print "a", "b", "c"          # commas also work
```

## Boxes (variables)

```text
name is "Ada"       # put it in a box
age = 5             # same thing with =
age += 1            # age is age + 1
age -= 1
```

## Numbers

```text
+  -  *  /  %  **
(2 + 3) * 4
```

## Text

```text
"hello" + " world"       # join
hello[0]                # h
hello[-1]               # o
len(hello)              # 5
upper(hello)            # HELLO
lower(hello)            # hello
trim("  hi  ")          # hi
split("a,b", ",")       # [a, b]
join(["a", "b"], "-")    # a-b
replace("banana", "na", "NA")
substr("abcdef", 1, 3)   # bcd
find("hello", "ll")      # 2
```

## Asking

```text
name is input "Your name? "
n is int(input "A number? ")
```

## Choices

```text
if x is greater than 10 then
    print "big"
elif x is greater than 5 then
    print "medium"
otherwise
    print "small"
end
```

```text
if x is 5 then print "five" end     # one line
```

## Comparing

```text
is          ==      is equal to
is not      !=      is not equal to
<  >  <=  >=
is greater than            is less than
is greater than or equal to
is less than or equal to
and   or   not
```

## Loops

```text
for i from 1 to 5 then
    print i
end

for i from 10 to 1 step -2 then
    print i
end

for item in [1, 2, 3] then
    print item
end

while n is less than 3 then
    n is n + 1
end

break       # stop the loop
continue    # skip to the next turn
```

## Lists

```text
nums is [3, 1, 2]
nums[0]        # 3
nums[-1]       # 2
nums[0] is 9   # change it
len(nums)      # 3
append(nums, 4)
sort(nums)
reverse(nums)
sum(nums)
range(0, 3)    # [0, 1, 2]
contains(nums, 2)
```

## Random and numbers

```text
rand()                  # 0 up to 1
rand_range(1, 10)
rand_int(1, 6)          # a dice roll!
choice(["red", "blue"])
shuffle(nums)
clamp(12, 0, 10)         # 10
max(3, 9)
min([4, 2, 8])          # 2
```

## Functions

```text
define add(a, b) then
    return a + b
end

print add(2, 3)
```

## Games (with the game feature)

```text
window 400 300 "My Game"

define on_update(dt) then
    if key_down "left" then x is x - 5 end
end

define on_draw() then
    clear "black"
    draw_circle x 150 20 "yellow"
    draw_rect 10 10 50 50 "red"
    draw_text "Score: " + score 10 10 20 "white"
end
```

```text
key_down "left"     key_pressed "space"
mouse_x   mouse_y   mouse_button_down "left"
load_sprite "p" "p.png"     draw_sprite "p" 10 10
load_sound "s" "s.wav"      play_sound "s"
```

## If you are stuck

1. Read the **line number** in the error.
2. Check your **quotes** and **spaces**.
3. Change **one** thing.
4. Ask a grown-up. 💛

---

[← Word list](10-words.md) · [Grown-ups](for-grown-ups.md)
