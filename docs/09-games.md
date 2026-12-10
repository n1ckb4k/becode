# 9. Making games 🎮

[← Previous](08-mistakes.md) · [Word list](10-words.md)

Now for the fun part: games with pictures, colors and moving things.

> Games need a special build of BeCode. Ask a grown-up to run:
>
> ```bash
> cargo run --features game -- examples/learning/09_game.bc
> ```

---

## First, a window

```text
window 400 300 "My Game"
```

That makes a window **400** pixels wide and **300** pixels tall,
with the title **My Game**.

A **pixel** is one tiny dot on the screen.

---

## Two special commands

In a game, two of your commands run again and again, very fast
(about 60 times every second):

```text
define on_update(dt) then
    # move things and read the keyboard here
end

define on_draw() then
    # paint the screen here
end
```

- **`on_update`** updates the game. `dt` is the time since the last turn.
- **`on_draw`** paints everything.

Think of it like a flip book:
update, draw, update, draw… so fast it looks alive!

---

## A bouncing ball

```text
window 400 300 "Bouncing Ball"

ball_x is 200
ball_y is 150
ball_dx is 3
ball_dy is 2

define on_update(dt) then
    ball_x is ball_x + ball_dx
    ball_y is ball_y + ball_dy

    if ball_x is greater than 380 or ball_x is less than 20 then
        ball_dx is -ball_dx
    end
    if ball_y is greater than 280 or ball_y is less than 20 then
        ball_dy is -ball_dy
    end
end

define on_draw() then
    clear "black"
    draw_circle ball_x ball_y 20 "yellow"
end
```

`ball_dx is -ball_dx` flips the direction. It is like the ball
bouncing off a wall.

---

## Drawing things

```text
clear "black"                                  # paint the background
draw_circle 200 150 30 "yellow"                 # x y radius color
draw_rect 50 50 100 20 "red"                    # x y width height color
draw_line 0 0 400 300 3 "white"                 # x1 y1 x2 y2 thickness color
draw_text "Hello!" 10 10 24 "white"             # text x y size color
```

Colors can be names: `"red"`, `"green"`, `"blue"`, `"black"`, `"white"`,
`"yellow"`, `"pink"`, `"orange"`, `"purple"`, `"skyblue"`…
or hex: `"#ff8800"`.

---

## Reading the keyboard

```text
define on_update(dt) then
    if key_down "left" then
        x is x - 5
    end
    if key_down "right" then
        x is x + 5
    end
end
```

- `key_down` is true **while** the key is held.
- `key_pressed` is true only the **moment** it goes down (good for jumping
  or shooting).

Keys you can use: `"left"`, `"right"`, `"up"`, `"down"`, `"space"`,
`"enter"`, letters like `"a"`, numbers like `"5"`, and `"f1"`–`"f12"`.

---

## The mouse

```text
print mouse_x
print mouse_y
if mouse_button_down "left" then
    draw_circle mouse_x mouse_y 10 "red"
end
```

---

## Your turn! ⭐

1. Change the ball to your favorite color.
2. Make the ball bigger or smaller.
3. Add a second ball with its own boxes.
4. Make a square that moves with the arrow keys.
5. Draw a smiley face with two circles and a line.

```text
window 300 300 "Smiley"

define on_draw() then
    clear "yellow"
    draw_circle 100 110 20 "black"
    draw_circle 200 110 20 "black"
    draw_line 100 200 200 200 6 "black"
end
```

> A game with no `on_update` still works. The window just never changes.

---

## Pictures and sounds (for later)

```text
load_sprite "player" "player.png"
draw_sprite "player" 100 100

load_sound "jump" "jump.wav"
play_sound "jump"
```

These need real picture and sound files next to your program.

---

## Words you learned

| Word | What it means |
|------|---------------|
| window | the box where the game appears |
| pixel | one tiny dot on the screen |
| `on_update` | runs every turn: move and listen |
| `on_draw` | runs every turn: paint |
| sprite | a picture |

Next: [the word list](10-words.md) · [the cheat sheet](11-cheat-sheet.md)
