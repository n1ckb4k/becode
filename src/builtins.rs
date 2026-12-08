//! # Built-in functions
//!
//! This module registers BeCode's core built-in functions (`print`, `input`,
//! math, type conversions, random numbers, ...). Game-specific built-ins live
//! in [`crate::game`] and are only available with `feature = "game"`.

use std::io::Write;

use crate::error::BeCodeError;
use crate::interpreter::Interpreter;
use crate::value::Value;

macro_rules! builtin {
    ($interp:expr, $name:expr, $func:path) => {
        $interp.define(
            $name,
            Value::Builtin {
                name: $name.to_string(),
                func: std::rc::Rc::new($func),
            },
        );
    };
}

/// Register every core built-in function in the interpreter.
pub fn register_core(interp: &mut Interpreter) {
    builtin!(interp, "print", print_fn);
    builtin!(interp, "input", input_fn);
    builtin!(interp, "int", int_fn);
    builtin!(interp, "float", float_fn);
    builtin!(interp, "str", str_fn);
    builtin!(interp, "bool", bool_fn);
    builtin!(interp, "len", len_fn);
    builtin!(interp, "type", type_fn);
    builtin!(interp, "abs", abs_fn);
    builtin!(interp, "max", max_fn);
    builtin!(interp, "min", min_fn);
    builtin!(interp, "round", round_fn);
    builtin!(interp, "floor", floor_fn);
    builtin!(interp, "ceil", ceil_fn);
    builtin!(interp, "sqrt", sqrt_fn);
    builtin!(interp, "pow", pow_fn);
    builtin!(interp, "rand", rand_fn);
    builtin!(interp, "rand_range", rand_range_fn);
}

// ---------------------------------------------------------------------------
// Built-in implementations
// ---------------------------------------------------------------------------

fn print_fn(_interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    let out: Vec<String> = args.iter().map(|v| v.to_string()).collect();
    println!("{}", out.join(" "));
    Ok(Value::Null)
}

fn input_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    let prompt = if args.is_empty() {
        String::new()
    } else {
        args[0].as_str(interp.current_span)?
    };
    print!("{}", prompt);
    std::io::stdout().flush().map_err(|e| {
        BeCodeError::io(format!("could not write prompt: {}", e))
    })?;
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .map_err(|e| BeCodeError::io(format!("could not read input: {}", e)))?;
    line = line.trim_end_matches(&['\n', '\r'][..]).to_string();
    Ok(Value::Str(line))
}

fn int_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime("int(value) expects 1 argument", interp.current_span));
    }
    let n = match &args[0] {
        Value::Num(n) => *n,
        Value::Str(s) => s.trim().parse::<f64>().map_err(|_| {
            BeCodeError::runtime(format!("cannot convert '{}' to a number", s), interp.current_span)
        })?,
        other => return Err(BeCodeError::runtime(
            format!("cannot convert {} to a number", other.type_name()),
            interp.current_span,
        )),
    };
    Ok(Value::Num(n.trunc() as f64))
}

fn float_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime("float(value) expects 1 argument", interp.current_span));
    }
    let n = match &args[0] {
        Value::Num(n) => *n,
        Value::Str(s) => s.trim().parse::<f64>().map_err(|_| {
            BeCodeError::runtime(format!("cannot convert '{}' to a number", s), interp.current_span)
        })?,
        other => return Err(BeCodeError::runtime(
            format!("cannot convert {} to a number", other.type_name()),
            interp.current_span,
        )),
    };
    Ok(Value::Num(n))
}

fn str_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime("str(value) expects 1 argument", interp.current_span));
    }
    Ok(Value::Str(args[0].to_string()))
}

fn bool_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime("bool(value) expects 1 argument", interp.current_span));
    }
    Ok(Value::Bool(args[0].is_truthy()))
}

fn len_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime("len(value) expects 1 argument", interp.current_span));
    }
    match &args[0] {
        Value::Str(s) => Ok(Value::Num(s.len() as f64)),
        Value::List(items) => Ok(Value::Num(items.len() as f64)),
        other => Err(BeCodeError::runtime(
            format!("len() does not work on {}", other.type_name()),
            interp.current_span,
        )),
    }
}

fn type_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime("type(value) expects 1 argument", interp.current_span));
    }
    Ok(Value::Str(args[0].type_name().to_string()))
}

fn abs_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime("abs(value) expects 1 argument", interp.current_span));
    }
    let n = args[0].as_num(interp.current_span)?;
    Ok(Value::Num(n.abs()))
}

fn max_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 2 {
        return Err(BeCodeError::runtime("max(a, b) expects 2 arguments", interp.current_span));
    }
    let a = args[0].as_num(interp.current_span)?;
    let b = args[1].as_num(interp.current_span)?;
    Ok(Value::Num(a.max(b)))
}

fn min_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 2 {
        return Err(BeCodeError::runtime("min(a, b) expects 2 arguments", interp.current_span));
    }
    let a = args[0].as_num(interp.current_span)?;
    let b = args[1].as_num(interp.current_span)?;
    Ok(Value::Num(a.min(b)))
}

fn round_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime("round(value) expects 1 argument", interp.current_span));
    }
    let n = args[0].as_num(interp.current_span)?;
    Ok(Value::Num(n.round()))
}

fn floor_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime("floor(value) expects 1 argument", interp.current_span));
    }
    let n = args[0].as_num(interp.current_span)?;
    Ok(Value::Num(n.floor()))
}

fn ceil_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime("ceil(value) expects 1 argument", interp.current_span));
    }
    let n = args[0].as_num(interp.current_span)?;
    Ok(Value::Num(n.ceil()))
}

fn sqrt_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime("sqrt(value) expects 1 argument", interp.current_span));
    }
    let n = args[0].as_num(interp.current_span)?;
    if n < 0.0 {
        return Err(BeCodeError::runtime("sqrt() of a negative number", interp.current_span));
    }
    Ok(Value::Num(n.sqrt()))
}

fn pow_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 2 {
        return Err(BeCodeError::runtime("pow(base, exp) expects 2 arguments", interp.current_span));
    }
    let a = args[0].as_num(interp.current_span)?;
    let b = args[1].as_num(interp.current_span)?;
    Ok(Value::Num(a.powf(b)))
}

fn rand_fn(_interp: &mut Interpreter, _args: &[Value]) -> Result<Value, BeCodeError> {
    Ok(Value::Num(_interp.next_rng()))
}

fn rand_range_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 2 {
        return Err(BeCodeError::runtime("rand_range(min, max) expects 2 arguments", interp.current_span));
    }
    let lo = args[0].as_num(interp.current_span)?;
    let hi = args[1].as_num(interp.current_span)?;
    let t = interp.next_rng();
    Ok(Value::Num(lo + t * (hi - lo)))
}
