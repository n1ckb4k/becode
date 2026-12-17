//! # BeCode command-line runner
//!
//! Usage:
//!
//! ```text
//! becode <file.bc>       run a program
//! becode -e "<code>"     run code from the command line
//! becode                 start the interactive prompt
//! ```
//!
//! With the `game` feature, the file may define `on_update(dt)` and
//! `on_draw()` callbacks to build a 2D game.

use becode::builtins;
use becode::Interpreter;

#[cfg(feature = "game")]
use becode::{game, Value};

#[cfg(not(feature = "game"))]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // A tree-walking interpreter uses a lot of stack per nested call, so run
    // it on a thread with a generous stack. Deep (but valid) recursion then
    // works, and runaway recursion is caught by the interpreter's own limit.
    let handle = std::thread::Builder::new()
        .stack_size(128 * 1024 * 1024)
        .spawn(move || {
            let mut interp = Interpreter::new();
            builtins::register_core(&mut interp);
            if let Err(e) = run_cli(&mut interp, &args) {
                eprintln!("{}", e);
                std::process::exit(1);
            }
        })
        .expect("could not start the interpreter thread");
    if handle.join().is_err() {
        std::process::exit(1);
    }
}

/// Run the command line interface (without the game feature).
#[cfg(not(feature = "game"))]
fn run_cli(interp: &mut Interpreter, args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        None => {
            repl(interp);
            Ok(())
        }
        Some("-h") | Some("--help") => {
            print_help();
            Ok(())
        }
        Some("-V") | Some("--version") => {
            println!("becode {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("-e") | Some("--eval") => {
            let code = args
                .get(1)
                .ok_or_else(|| "'-e' needs a program to run".to_string())?;
            interp.run_source(code).map_err(|e| e.to_string())
        }
        Some(path) if path.starts_with('-') => {
            Err(format!("unknown option '{}'\nTry 'becode --help'.", path))
        }
        Some(path) => interp.run_file(path).map_err(|e| e.to_string()),
    }
}

#[cfg(not(feature = "game"))]
fn print_help() {
    println!(
        "BeCode {} - a beginner-friendly programming language

Usage:
  becode <file.bc>       run a program
  becode -e \"<code>\"     run code from the command line
  becode                 start the interactive prompt

Options:
  -h, --help             show this help
  -V, --version          show the version

For games, build with the `game` feature: cargo run --features game -- <file.bc>",
        env!("CARGO_PKG_VERSION")
    );
}

/// A small interactive prompt. Single lines run immediately; after a block
/// opener (`... then`) keep typing and finish with an empty line.
#[cfg(not(feature = "game"))]
fn repl(interp: &mut Interpreter) {
    use std::io::Write;

    println!(
        "BeCode {} - type 'exit' or press Ctrl+D to quit",
        env!("CARGO_PKG_VERSION")
    );
    let mut buffer = String::new();
    loop {
        print!("{}", if buffer.is_empty() { "> " } else { "... " });
        let _ = std::io::stdout().flush();

        let mut line = String::new();
        match std::io::stdin().read_line(&mut line) {
            Ok(0) => {
                println!();
                break;
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("could not read input: {}", e);
                break;
            }
        }
        let trimmed = line.trim();
        if buffer.is_empty() {
            match trimmed {
                "" => continue,
                "exit" | "quit" => break,
                _ => {}
            }
            if trimmed.ends_with("then") || trimmed == "otherwise" || trimmed == "else" {
                buffer.push_str(&line);
                continue;
            }
            run_repl_source(interp, &line);
        } else if trimmed.is_empty() {
            let source = std::mem::take(&mut buffer);
            run_repl_source(interp, &source);
        } else {
            buffer.push_str(&line);
        }
    }
}

#[cfg(not(feature = "game"))]
fn run_repl_source(interp: &mut Interpreter, source: &str) {
    if let Err(e) = interp.run_source(source) {
        eprintln!("{}", e);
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
