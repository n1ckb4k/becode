# BeCode 2D game API

This document lists every command BeCode provides for making 2D games. The
game module is available when BeCode is built with the `game` feature:

```bash
cargo run --features game -- examples/game.bc
```

All game commands are ordinary functions. A game script is a normal BeCode
program; after the top-level code runs, the engine looks for two callbacks
and calls them every frame:

- `on_update(dt)` — update positions, read input, etc. (`dt` = seconds since
  the last frame).
- `on_draw()` — draw everything.

## Opening a window

### `window(width, height, title)`

Open the game window.

```text
window 400 300 "My BeCode Game"
```

You must call this before any drawing command. It also switches the program
into game mode, so after the script finishes the engine starts calling
`on_update` / `on_draw` every frame.

## Clearing the screen

### `clear(color)`

Fill the whole window with one color. Call this at the start of `on_draw`.

```text
clear "black"
clear "skyblue"
clear "#2a2a2a"
clear "rgb(34, 34, 34)"
```

## Colors

Colors can be given as:

- A color name: `"red"`, `"green"`, `"blue"`, `"black"`, `"white"`,
  `"yellow"`, `"magenta"`, `"gray"`, `"lime"`, `"pink"`, `"purple"`,
  `"orange"`, `"beige"`, `"brown"`, `"maroon"`, `"gold"`, `"skyblue"`
- A hex string: `"#ff0000"`, `"#2a2a2a"`, `"#ff0000ff"` (with alpha)
- An RGB string: `"rgb(255, 0, 0)"`

## Drawing shapes

### `draw_rect(x, y, width, height, color)`

Draw a filled rectangle.

```text
draw_rect 100 100 50 50 "red"
```

### `draw_circle(x, y, radius, color)`

Draw a filled circle.

```text
draw_circle 200 150 30 "yellow"
```

### `draw_line(x1, y1, x2, y2, thickness, color)`

Draw a line.

```text
draw_line 0 0 400 300 3 "white"
```

### `draw_triangle(x1, y1, x2, y2, x3, y3, color)`

Draw a filled triangle with the three corner points.

```text
draw_triangle 200 50 150 150 250 150 "green"
```

## Drawing text

### `draw_text(text, x, y, size, color)`

Draw text on the screen.

```text
draw_text "Score: " + str(score) 10 10 20 "white"
```

### `text_width(text, size)`

How wide text will be when drawn (in pixels). Useful for centering.

```text
w is text_width "Hello" 20
draw_text "Hello" (400 - w) / 2 100 20 "white"
```

## Sprites (images)

### `load_sprite(name, path)`

Load an image file and remember it under `name`. The image is loaded before
the first frame.

```text
load_sprite "player" "player.png"
```

### `draw_sprite(name, x, y)`

Draw a loaded sprite at `x`, `y`.

```text
draw_sprite "player" ball_x ball_y
```

You must call `load_sprite` before `draw_sprite`, otherwise you get a
runtime error.

### `draw_sprite_scaled(name, x, y, scale)`

Draw a loaded sprite bigger or smaller. `scale` is a number: `1` is the
normal size, `2` is twice as big, `0.5` is half.

```text
draw_sprite_scaled "player" 100 100 2
```

## Input

### `key_pressed(key)`

Returns `true` the moment the key was pressed this frame. Good for one-shot
actions (jump, shoot, start).

```text
if key_pressed "space" then
    ball_dy is -ball_dy
end
```

### `key_down(key)`

Returns `true` while the key is held down. Good for continuous movement.

```text
if key_down "left" then paddle_x is paddle_x - 6 end
```

### `key_released(key)`

Returns `true` the moment the key is let go. Good for stopping something.

```text
if key_released "space" then
    print "let go!"
end
```

### `mouse_x` / `mouse_y`

The current mouse position (numbers).

```text
draw_circle mouse_x mouse_y 5 "cyan"
```

### `mouse_button_down(button)`

Returns `true` while the mouse button is held. `button` is `"left"`,
`"right"`, or `"middle"`.

```text
if mouse_button_down "left" then
    print "click!"
end
```

### `mouse_button_pressed(button)`

Returns `true` only on the first frame the button goes down. Use it for
one-shot clicks; use `mouse_button_down` for holding.

```text
if mouse_button_pressed "left" then
    print "one click!"
end
```

### `screen_width` / `screen_height`

The size of the window in pixels.

```text
draw_circle screen_width / 2 screen_height / 2 10 "red"
```

### Key names

Recognized key names include:

`left`, `right`, `up`, `down`, `space`, `enter`, `escape`, `esc`, `tab`,
`backspace`, `delete`, `shift`, `ctrl`, `alt`, and any single letter
`a`–`z`, digit `0`–`9`, or function key `f1`–`f12`.

## Game info

### `fps()`

How many frames per second the game is drawing. Useful for a performance
counter.

```text
draw_text "FPS: " + str(fps()) 10 30 16 "white"
```

## Sound

### `load_sound(name, path)`

Load a sound file under `name`. Loaded before the first frame.

```text
load_sound "jump" "jump.wav"
```

### `play_sound(name)`

Play a loaded sound.

```text
play_sound "jump"
```

### `play_sound_looped(name)`

Play a loaded sound again and again (music, for example) until it is
stopped with `stop_sound`.

```text
play_sound_looped "music"
```

### `stop_sound(name)`

Stop a loaded sound.

```text
stop_sound "jump"
```

## Complete example: paddle ball

```text
window 400 300 "BeCode Paddle Ball"

paddle_x is 175
paddle_w is 80
ball_x is 200
ball_y is 150
ball_dx is 3
ball_dy is 2
score is 0

define on_update(dt) then
    if key_pressed "left" then paddle_x is paddle_x - 6 end
    if key_pressed "right" then paddle_x is paddle_x + 6 end
    if paddle_x is less than 0 then paddle_x is 0 end
    if paddle_x is greater than 400 - paddle_w then paddle_x is 400 - paddle_w end

    ball_x is ball_x + ball_dx
    ball_y is ball_y + ball_dy

    if ball_x is less than 10 or ball_x is greater than 390 then ball_dx is -ball_dx end
    if ball_y is less than 10 then ball_dy is -ball_dy end

    if ball_y is greater than 290 then
        if ball_x is greater than paddle_x and ball_x is less than paddle_x + paddle_w then
            ball_dy is -ball_dy
            score is score + 1
        otherwise
            print "Game over!  Score: " + str(score)
        end
    end
end

define on_draw() then
    clear "black"
    draw_rect paddle_x 290 paddle_w 10 "white"
    draw_circle ball_x ball_y 8 "yellow"
    draw_text "Score: " + str(score) 10 10 20 "white"
end
```

## How it works under the hood

Game commands are implemented on top of [macroquad](https://macroquad.rs), a
small Rust game engine. When you run a game:

1. The top-level script runs and defines `on_update` / `on_draw`, loads
   assets, and opens the window.
2. Every pending sprite and sound is loaded.
3. Each frame, `on_update(dt)` runs, then `on_draw()` runs, then the frame
   is shown.
