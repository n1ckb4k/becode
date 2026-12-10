//! # 2D game module
//!
//! This module is only compiled with `feature = "game"`. It provides the
//! [`GameContext`] (textures, sounds, and pending asset loads) and registers
//! all of BeCode's 2D game commands as built-in functions.
//!
//! Game commands are built on top of [macroquad](https://macroquad.rs), a
//! small and beginner-friendly 2D game engine for Rust.
//!
//! ## How a game runs
//!
//! A BeCode game script is an ordinary BeCode program. After the top-level
//! code runs (defining functions, loading assets, opening a window), the
//! interpreter looks for two callbacks and calls them every frame:
//!
//! - `on_update(dt)` — called once per frame with the time in seconds since
//!   the last frame. Use this to move objects and read input.
//! - `on_draw()` — called once per frame. Use this to draw everything.
//!
//! Example:
//! ```text
//! window 400 300 "Bouncing Ball"
//! ball_x is 200
//! ball_y is 150
//! ball_dx is 3
//! ball_dy is 2
//!
//! define on_update(dt) then
//!   ball_x is ball_x + ball_dx
//!   ball_y is ball_y + ball_dy
//!   if ball_x is greater than 380 or ball_x is less than 20 then ball_dx is -ball_dx end
//!   if ball_y is greater than 280 or ball_y is less than 20 then ball_dy is -ball_dy end
//! end
//!
//! define on_draw() then
//!   clear "black"
//!   draw_circle ball_x ball_y 20 "yellow"
//! end
//! ```

use std::collections::HashMap;

use crate::error::BeCodeError;
use crate::interpreter::Interpreter;
use crate::value::Value;

use macroquad::audio::{load_sound, play_sound, stop_sound, PlaySoundParams, Sound};
use macroquad::color::{self, Color};
use macroquad::input::{self, KeyCode, MouseButton};
use macroquad::math::vec2;
use macroquad::shapes::{draw_circle, draw_line, draw_rectangle, draw_triangle};
use macroquad::text::{draw_text, measure_text};
use macroquad::texture::{
    draw_texture, draw_texture_ex, load_texture, DrawTextureParams, Texture2D,
};
use macroquad::window::{self, request_new_screen_size};

/// The 2D game context.
pub struct GameContext {
    /// Loaded textures by sprite name.
    pub textures: HashMap<String, Texture2D>,
    /// Textures waiting to be loaded (name, path).
    pub pending_textures: Vec<(String, String)>,
    /// Loaded sounds by name.
    pub sounds: HashMap<String, Sound>,
    /// Sounds waiting to be loaded (name, path).
    pub pending_sounds: Vec<(String, String)>,
    /// Requested window width in pixels.
    pub screen_w: f32,
    /// Requested window height in pixels.
    pub screen_h: f32,
}

impl GameContext {
    pub fn new() -> Self {
        Self {
            textures: HashMap::new(),
            pending_textures: Vec::new(),
            sounds: HashMap::new(),
            pending_sounds: Vec::new(),
            screen_w: 800.0,
            screen_h: 600.0,
        }
    }

    /// Load every pending texture and sound. Called once, before the first
    /// frame, from inside `macroquad::main`.
    pub async fn preload_assets(&mut self) -> Result<(), BeCodeError> {
        for (name, path) in self.pending_textures.drain(..) {
            let texture = load_texture(&path).await.map_err(|e| {
                BeCodeError::runtime(
                    format!("could not load sprite '{}' from '{}': {}", name, path, e),
                    crate::error::Span::new(0, 0),
                )
            })?;
            self.textures.insert(name, texture);
        }
        for (name, path) in self.pending_sounds.drain(..) {
            let sound = load_sound(&path).await.map_err(|e| {
                BeCodeError::runtime(
                    format!("could not load sound '{}' from '{}': {}", name, path, e),
                    crate::error::Span::new(0, 0),
                )
            })?;
            self.sounds.insert(name, sound);
        }
        Ok(())
    }
}

/// Parse a color string into a macroquad `Color`.
pub fn parse_color(s: &str) -> Result<Color, BeCodeError> {
    let s = s.trim();
    let lower = s.to_lowercase();
    match lower.as_str() {
        "white" => return Ok(color::WHITE),
        "black" => return Ok(color::BLACK),
        "red" => return Ok(color::RED),
        "green" => return Ok(color::GREEN),
        "blue" => return Ok(color::BLUE),
        "yellow" => return Ok(color::YELLOW),
        "magenta" => return Ok(color::MAGENTA),
        "gray" | "grey" => return Ok(color::GRAY),
        "lime" => return Ok(color::LIME),
        "pink" => return Ok(color::PINK),
        "purple" => return Ok(color::PURPLE),
        "orange" => return Ok(color::ORANGE),
        "beige" => return Ok(color::BEIGE),
        "brown" => return Ok(color::BROWN),
        "maroon" => return Ok(color::MAROON),
        "gold" => return Ok(color::GOLD),
        "skyblue" => return Ok(color::SKYBLUE),
        _ => {}
    }
    if let Some(rest) = s.strip_prefix('#') {
        let v = u32::from_str_radix(rest, 16).map_err(|_| {
            BeCodeError::runtime(
                format!("invalid color '{}'", s),
                crate::error::Span::new(0, 0),
            )
        })?;
        if rest.len() == 6 {
            return Ok(Color::from_rgba(
                ((v >> 16) & 0xff) as u8,
                ((v >> 8) & 0xff) as u8,
                (v & 0xff) as u8,
                255,
            ));
        }
        if rest.len() == 8 {
            return Ok(Color::from_rgba(
                ((v >> 24) & 0xff) as u8,
                ((v >> 16) & 0xff) as u8,
                ((v >> 8) & 0xff) as u8,
                (v & 0xff) as u8,
            ));
        }
        return Err(BeCodeError::runtime(
            format!("invalid color '{}'", s),
            crate::error::Span::new(0, 0),
        ));
    }
    if let Some(inner) = s.strip_prefix("rgb(").and_then(|x| x.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split(',').map(|x| x.trim()).collect();
        if parts.len() == 3 {
            let r = parts[0].parse::<u8>().map_err(|_| {
                BeCodeError::runtime(
                    format!("invalid color '{}'", s),
                    crate::error::Span::new(0, 0),
                )
            })?;
            let g = parts[1].parse::<u8>().map_err(|_| {
                BeCodeError::runtime(
                    format!("invalid color '{}'", s),
                    crate::error::Span::new(0, 0),
                )
            })?;
            let b = parts[2].parse::<u8>().map_err(|_| {
                BeCodeError::runtime(
                    format!("invalid color '{}'", s),
                    crate::error::Span::new(0, 0),
                )
            })?;
            return Ok(Color::from_rgba(r, g, b, 255));
        }
    }
    Err(BeCodeError::runtime(
        format!("unknown color '{}'", s),
        crate::error::Span::new(0, 0),
    ))
}

/// Map a key name string to a macroquad `KeyCode`.
pub fn parse_key(s: &str) -> Option<KeyCode> {
    let s = s.to_lowercase();
    let named = match s.as_str() {
        "left" => Some(KeyCode::Left),
        "right" => Some(KeyCode::Right),
        "up" => Some(KeyCode::Up),
        "down" => Some(KeyCode::Down),
        "space" => Some(KeyCode::Space),
        "enter" | "return" => Some(KeyCode::Enter),
        "escape" | "esc" => Some(KeyCode::Escape),
        "tab" => Some(KeyCode::Tab),
        "backspace" => Some(KeyCode::Backspace),
        "delete" => Some(KeyCode::Delete),
        "shift" => Some(KeyCode::LeftShift),
        "ctrl" => Some(KeyCode::LeftControl),
        "alt" => Some(KeyCode::LeftAlt),
        _ => None,
    };
    if let Some(code) = named {
        return Some(code);
    }
    if s.len() == 1 {
        let c = s.chars().next().unwrap();
        if c.is_ascii_lowercase() {
            return Some(match c {
                'a' => KeyCode::A,
                'b' => KeyCode::B,
                'c' => KeyCode::C,
                'd' => KeyCode::D,
                'e' => KeyCode::E,
                'f' => KeyCode::F,
                'g' => KeyCode::G,
                'h' => KeyCode::H,
                'i' => KeyCode::I,
                'j' => KeyCode::J,
                'k' => KeyCode::K,
                'l' => KeyCode::L,
                'm' => KeyCode::M,
                'n' => KeyCode::N,
                'o' => KeyCode::O,
                'p' => KeyCode::P,
                'q' => KeyCode::Q,
                'r' => KeyCode::R,
                's' => KeyCode::S,
                't' => KeyCode::T,
                'u' => KeyCode::U,
                'v' => KeyCode::V,
                'w' => KeyCode::W,
                'x' => KeyCode::X,
                'y' => KeyCode::Y,
                'z' => KeyCode::Z,
                _ => return None,
            });
        }
        if c.is_ascii_digit() {
            return Some(match c {
                '0' => KeyCode::Key0,
                '1' => KeyCode::Key1,
                '2' => KeyCode::Key2,
                '3' => KeyCode::Key3,
                '4' => KeyCode::Key4,
                '5' => KeyCode::Key5,
                '6' => KeyCode::Key6,
                '7' => KeyCode::Key7,
                '8' => KeyCode::Key8,
                '9' => KeyCode::Key9,
                _ => return None,
            });
        }
    }
    if s.len() == 2 && s.starts_with('f') {
        if let Some(d) = s.chars().nth(1) {
            if let Some(n) = d.to_digit(10) {
                if (1..=12).contains(&n) {
                    return Some(match n {
                        1 => KeyCode::F1,
                        2 => KeyCode::F2,
                        3 => KeyCode::F3,
                        4 => KeyCode::F4,
                        5 => KeyCode::F5,
                        6 => KeyCode::F6,
                        7 => KeyCode::F7,
                        8 => KeyCode::F8,
                        9 => KeyCode::F9,
                        _ => match n {
                            10 => KeyCode::F10,
                            11 => KeyCode::F11,
                            12 => KeyCode::F12,
                            _ => return None,
                        },
                    });
                }
            }
        }
    }
    None
}

/// Map a mouse button name to a macroquad `MouseButton`.
pub fn parse_mouse_button(s: &str) -> Option<MouseButton> {
    match s.to_lowercase().as_str() {
        "left" => Some(MouseButton::Left),
        "right" => Some(MouseButton::Right),
        "middle" => Some(MouseButton::Middle),
        _ => None,
    }
}

/// Require that a game context exists, returning a readable reference.
fn ctx(interp: &Interpreter) -> Result<&std::rc::Rc<std::cell::RefCell<GameContext>>, BeCodeError> {
    interp.game_ctx.as_ref().ok_or_else(|| {
        BeCodeError::runtime(
            "no window open yet — call window(width, height, title) first",
            interp.current_span,
        )
    })
}

/// Register every game built-in function in the interpreter.
pub fn register_game(interp: &mut Interpreter) {
    macro_rules! builtin {
        ($name:expr, $func:path) => {
            interp.define(
                $name,
                Value::Builtin {
                    name: $name.to_string(),
                    func: std::rc::Rc::new($func),
                },
            );
        };
    }

    builtin!("window", window_fn);
    builtin!("clear", clear_fn);
    builtin!("draw_rect", draw_rect_fn);
    builtin!("draw_circle", draw_circle_fn);
    builtin!("draw_line", draw_line_fn);
    builtin!("draw_text", draw_text_fn);
    builtin!("load_sprite", load_sprite_fn);
    builtin!("draw_sprite", draw_sprite_fn);
    builtin!("key_pressed", key_pressed_fn);
    builtin!("key_down", key_down_fn);
    builtin!("mouse_x", mouse_x_fn);
    builtin!("mouse_y", mouse_y_fn);
    builtin!("mouse_button_down", mouse_button_down_fn);
    builtin!("load_sound", load_sound_fn);
    builtin!("play_sound", play_sound_fn);
    builtin!("play_sound_looped", play_sound_looped_fn);
    builtin!("stop_sound", stop_sound_fn);
    builtin!("key_released", key_released_fn);
    builtin!("mouse_button_pressed", mouse_button_pressed_fn);
    builtin!("screen_width", screen_width_fn);
    builtin!("screen_height", screen_height_fn);
    builtin!("fps", fps_fn);
    builtin!("draw_triangle", draw_triangle_fn);
    builtin!("draw_sprite_scaled", draw_sprite_scaled_fn);
    builtin!("text_width", text_width_fn);
}

// ---------------------------------------------------------------------------
// Built-in implementations
// ---------------------------------------------------------------------------

fn window_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 3 {
        return Err(crate::error::BeCodeError::runtime(
            "window(width, height, title) expects 3 arguments",
            interp.current_span,
        ));
    }
    let w = args[0].as_num(interp.current_span)?;
    let h = args[1].as_num(interp.current_span)?;
    let _title = args[2].as_str(interp.current_span)?;
    let ctx = std::rc::Rc::new(std::cell::RefCell::new(GameContext::new()));
    {
        let mut g = ctx.borrow_mut();
        g.screen_w = w as f32;
        g.screen_h = h as f32;
    }
    request_new_screen_size(w as f32, h as f32);
    interp.game_mode = true;
    interp.game_ctx = Some(ctx);
    Ok(Value::Null)
}

fn clear_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(crate::error::BeCodeError::runtime(
            "clear(color) expects 1 argument",
            interp.current_span,
        ));
    }
    let color = parse_color(&args[0].as_str(interp.current_span)?)?;
    window::clear_background(color);
    Ok(Value::Null)
}

fn draw_rect_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 5 {
        return Err(crate::error::BeCodeError::runtime(
            "draw_rect(x, y, width, height, color) expects 5 arguments",
            interp.current_span,
        ));
    }
    let x = args[0].as_num(interp.current_span)? as f32;
    let y = args[1].as_num(interp.current_span)? as f32;
    let w = args[2].as_num(interp.current_span)? as f32;
    let h = args[3].as_num(interp.current_span)? as f32;
    let color = parse_color(&args[4].as_str(interp.current_span)?)?;
    draw_rectangle(x, y, w, h, color);
    Ok(Value::Null)
}

fn draw_circle_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 4 {
        return Err(crate::error::BeCodeError::runtime(
            "draw_circle(x, y, radius, color) expects 4 arguments",
            interp.current_span,
        ));
    }
    let x = args[0].as_num(interp.current_span)? as f32;
    let y = args[1].as_num(interp.current_span)? as f32;
    let radius = args[2].as_num(interp.current_span)? as f32;
    let color = parse_color(&args[3].as_str(interp.current_span)?)?;
    draw_circle(x, y, radius, color);
    Ok(Value::Null)
}

fn draw_line_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 6 {
        return Err(crate::error::BeCodeError::runtime(
            "draw_line(x1, y1, x2, y2, thickness, color) expects 6 arguments",
            interp.current_span,
        ));
    }
    let x1 = args[0].as_num(interp.current_span)? as f32;
    let y1 = args[1].as_num(interp.current_span)? as f32;
    let x2 = args[2].as_num(interp.current_span)? as f32;
    let y2 = args[3].as_num(interp.current_span)? as f32;
    let thickness = args[4].as_num(interp.current_span)? as f32;
    let color = parse_color(&args[5].as_str(interp.current_span)?)?;
    draw_line(x1, y1, x2, y2, thickness, color);
    Ok(Value::Null)
}

fn draw_text_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 5 {
        return Err(crate::error::BeCodeError::runtime(
            "draw_text(text, x, y, size, color) expects 5 arguments",
            interp.current_span,
        ));
    }
    let text = args[0].as_str(interp.current_span)?;
    let x = args[1].as_num(interp.current_span)? as f32;
    let y = args[2].as_num(interp.current_span)? as f32;
    let size = args[3].as_num(interp.current_span)? as f32;
    let color = parse_color(&args[4].as_str(interp.current_span)?)?;
    draw_text(&text, x, y, size, color);
    Ok(Value::Null)
}

fn load_sprite_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 2 {
        return Err(crate::error::BeCodeError::runtime(
            "load_sprite(name, path) expects 2 arguments",
            interp.current_span,
        ));
    }
    let name = args[0].as_str(interp.current_span)?;
    let path = args[1].as_str(interp.current_span)?;
    let g = ctx(interp)?;
    g.borrow_mut().pending_textures.push((name, path));
    Ok(Value::Null)
}

fn draw_sprite_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 3 {
        return Err(crate::error::BeCodeError::runtime(
            "draw_sprite(name, x, y) expects 3 arguments",
            interp.current_span,
        ));
    }
    let name = args[0].as_str(interp.current_span)?;
    let x = args[1].as_num(interp.current_span)? as f32;
    let y = args[2].as_num(interp.current_span)? as f32;
    let g = ctx(interp)?;
    let borrowed = g.borrow();
    let texture = borrowed.textures.get(&name).ok_or_else(|| {
        crate::error::BeCodeError::runtime(
            format!("sprite '{}' is not loaded (call load_sprite first)", name),
            interp.current_span,
        )
    })?;
    draw_texture(texture, x, y, color::WHITE);
    Ok(Value::Null)
}

fn key_pressed_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(crate::error::BeCodeError::runtime(
            "key_pressed(key) expects 1 argument",
            interp.current_span,
        ));
    }
    let key = args[0].as_str(interp.current_span)?;
    let code = parse_key(&key).ok_or_else(|| {
        crate::error::BeCodeError::runtime(format!("unknown key '{}'", key), interp.current_span)
    })?;
    Ok(Value::Bool(input::is_key_pressed(code)))
}

fn key_down_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(crate::error::BeCodeError::runtime(
            "key_down(key) expects 1 argument",
            interp.current_span,
        ));
    }
    let key = args[0].as_str(interp.current_span)?;
    let code = parse_key(&key).ok_or_else(|| {
        crate::error::BeCodeError::runtime(format!("unknown key '{}'", key), interp.current_span)
    })?;
    Ok(Value::Bool(input::is_key_down(code)))
}

fn mouse_x_fn(_interp: &mut Interpreter, _args: &[Value]) -> Result<Value, BeCodeError> {
    let (x, _) = input::mouse_position();
    Ok(Value::Num(x as f64))
}

fn mouse_y_fn(_interp: &mut Interpreter, _args: &[Value]) -> Result<Value, BeCodeError> {
    let (_, y) = input::mouse_position();
    Ok(Value::Num(y as f64))
}

fn mouse_button_down_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(crate::error::BeCodeError::runtime(
            "mouse_button_down(button) expects 1 argument",
            interp.current_span,
        ));
    }
    let button = args[0].as_str(interp.current_span)?;
    let b = parse_mouse_button(&button).ok_or_else(|| {
        crate::error::BeCodeError::runtime(
            format!("unknown mouse button '{}'", button),
            interp.current_span,
        )
    })?;
    Ok(Value::Bool(input::is_mouse_button_down(b)))
}

fn load_sound_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 2 {
        return Err(crate::error::BeCodeError::runtime(
            "load_sound(name, path) expects 2 arguments",
            interp.current_span,
        ));
    }
    let name = args[0].as_str(interp.current_span)?;
    let path = args[1].as_str(interp.current_span)?;
    let g = ctx(interp)?;
    g.borrow_mut().pending_sounds.push((name, path));
    Ok(Value::Null)
}

fn play_sound_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(crate::error::BeCodeError::runtime(
            "play_sound(name) expects 1 argument",
            interp.current_span,
        ));
    }
    let name = args[0].as_str(interp.current_span)?;
    let g = ctx(interp)?;
    let borrowed = g.borrow();
    let sound = borrowed.sounds.get(&name).ok_or_else(|| {
        crate::error::BeCodeError::runtime(
            format!("sound '{}' is not loaded (call load_sound first)", name),
            interp.current_span,
        )
    })?;
    play_sound(
        sound,
        PlaySoundParams {
            looped: false,
            volume: 1.0,
        },
    );
    Ok(Value::Null)
}

fn stop_sound_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(crate::error::BeCodeError::runtime(
            "stop_sound(name) expects 1 argument",
            interp.current_span,
        ));
    }
    let name = args[0].as_str(interp.current_span)?;
    let g = ctx(interp)?;
    let borrowed = g.borrow();
    let sound = borrowed.sounds.get(&name).ok_or_else(|| {
        crate::error::BeCodeError::runtime(
            format!("sound '{}' is not loaded (call load_sound first)", name),
            interp.current_span,
        )
    })?;
    stop_sound(sound);
    Ok(Value::Null)
}

fn play_sound_looped_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(crate::error::BeCodeError::runtime(
            "play_sound_looped(name) expects 1 argument",
            interp.current_span,
        ));
    }
    let name = args[0].as_str(interp.current_span)?;
    let g = ctx(interp)?;
    let borrowed = g.borrow();
    let sound = borrowed.sounds.get(&name).ok_or_else(|| {
        crate::error::BeCodeError::runtime(
            format!("sound '{}' is not loaded (call load_sound first)", name),
            interp.current_span,
        )
    })?;
    play_sound(
        sound,
        PlaySoundParams {
            looped: true,
            volume: 1.0,
        },
    );
    Ok(Value::Null)
}

fn key_released_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(crate::error::BeCodeError::runtime(
            "key_released(key) expects 1 argument",
            interp.current_span,
        ));
    }
    let key = args[0].as_str(interp.current_span)?;
    let code = parse_key(&key).ok_or_else(|| {
        crate::error::BeCodeError::runtime(format!("unknown key '{}'", key), interp.current_span)
    })?;
    Ok(Value::Bool(input::is_key_released(code)))
}

fn mouse_button_pressed_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(crate::error::BeCodeError::runtime(
            "mouse_button_pressed(button) expects 1 argument",
            interp.current_span,
        ));
    }
    let button = args[0].as_str(interp.current_span)?;
    let b = parse_mouse_button(&button).ok_or_else(|| {
        crate::error::BeCodeError::runtime(
            format!("unknown mouse button '{}'", button),
            interp.current_span,
        )
    })?;
    Ok(Value::Bool(input::is_mouse_button_pressed(b)))
}

fn screen_width_fn(_interp: &mut Interpreter, _args: &[Value]) -> Result<Value, BeCodeError> {
    Ok(Value::Num(window::screen_width() as f64))
}

fn screen_height_fn(_interp: &mut Interpreter, _args: &[Value]) -> Result<Value, BeCodeError> {
    Ok(Value::Num(window::screen_height() as f64))
}

fn fps_fn(_interp: &mut Interpreter, _args: &[Value]) -> Result<Value, BeCodeError> {
    Ok(Value::Num(macroquad::time::get_fps() as f64))
}

fn draw_triangle_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 7 {
        return Err(crate::error::BeCodeError::runtime(
            "draw_triangle(x1, y1, x2, y2, x3, y3, color) expects 7 arguments",
            interp.current_span,
        ));
    }
    let x1 = args[0].as_num(interp.current_span)? as f32;
    let y1 = args[1].as_num(interp.current_span)? as f32;
    let x2 = args[2].as_num(interp.current_span)? as f32;
    let y2 = args[3].as_num(interp.current_span)? as f32;
    let x3 = args[4].as_num(interp.current_span)? as f32;
    let y3 = args[5].as_num(interp.current_span)? as f32;
    let color = parse_color(&args[6].as_str(interp.current_span)?)?;
    draw_triangle(vec2(x1, y1), vec2(x2, y2), vec2(x3, y3), color);
    Ok(Value::Null)
}

fn draw_sprite_scaled_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 4 {
        return Err(crate::error::BeCodeError::runtime(
            "draw_sprite_scaled(name, x, y, scale) expects 4 arguments",
            interp.current_span,
        ));
    }
    let name = args[0].as_str(interp.current_span)?;
    let x = args[1].as_num(interp.current_span)? as f32;
    let y = args[2].as_num(interp.current_span)? as f32;
    let scale = args[3].as_num(interp.current_span)? as f32;
    let g = ctx(interp)?;
    let borrowed = g.borrow();
    let texture = borrowed.textures.get(&name).ok_or_else(|| {
        crate::error::BeCodeError::runtime(
            format!("sprite '{}' is not loaded (call load_sprite first)", name),
            interp.current_span,
        )
    })?;
    let size = vec2(texture.width() * scale, texture.height() * scale);
    draw_texture_ex(
        texture,
        x,
        y,
        color::WHITE,
        DrawTextureParams {
            dest_size: Some(size),
            ..Default::default()
        },
    );
    Ok(Value::Null)
}

fn text_width_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 2 {
        return Err(crate::error::BeCodeError::runtime(
            "text_width(text, size) expects 2 arguments",
            interp.current_span,
        ));
    }
    let text = args[0].as_str(interp.current_span)?;
    let size = args[1].as_num(interp.current_span)? as u16;
    let measurement = measure_text(&text, None, size, 1.0);
    Ok(Value::Num(measurement.width as f64))
}
