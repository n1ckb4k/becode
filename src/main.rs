//! # BeCode command-line runner
//!
//! Usage:
//!
//! ```text
//! becode <file.bc>
//! ```
//!
//! Run a BeCode source file. With the `game` feature, the file may define
//! `on_update(dt)` and `on_draw()` callbacks to build a 2D game.

use becode::builtins;
use becode::Interpreter;

#[cfg(feature = "game")]
use becode::{game, Value};

#[cfg(not(feature = "game"))]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: becode <file.bc>");
        eprintln!("This build was compiled without the `game` feature.");
        std::process::exit(2);
    }
    let mut interp = Interpreter::new();
    builtins::register_core(&mut interp);
    if let Err(e) = interp.run_file(&args[1]) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

#[cfg(feature = "game")]
#[macroquad::main("BeCode")]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: becode <file.bc>");
        std::process::exit(2);
    }

    let mut interp = Interpreter::new();
    builtins::register_core(&mut interp);
    game::register_game(&mut interp);

    // Run the user's program. This defines functions, loads assets, and
    // optionally opens a window.
    if let Err(e) = interp.run_file(&args[1]) {
        eprintln!("{}", e);
        std::process::exit(1);
    }

    // Preload every asset the script asked for before the first frame.
    if let Some(ctx) = interp.game_ctx.as_ref() {
        if let Err(e) = ctx.borrow_mut().preload_assets().await {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }

    if interp.game_mode {
        let has_update = interp.globals.borrow().get("on_update").is_some();
        let has_draw = interp.globals.borrow().get("on_draw").is_some();
        loop {
            if has_update {
                let dt = macroquad::time::get_frame_time() as f64;
                if let Err(e) = interp.call_global("on_update", vec![Value::Num(dt)]) {
                    eprintln!("on_update error: {}", e);
                    std::process::exit(1);
                }
            }
            if has_draw {
                if let Err(e) = interp.call_global("on_draw", vec![]) {
                    eprintln!("on_draw error: {}", e);
                    std::process::exit(1);
                }
            }
            macroquad::window::next_frame().await;
        }
    }
}
