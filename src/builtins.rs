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
    builtin!(interp, "range", range_fn);
    builtin!(interp, "upper", upper_fn);
    builtin!(interp, "lower", lower_fn);
    builtin!(interp, "trim", trim_fn);
    builtin!(interp, "split", split_fn);
    builtin!(interp, "join", join_fn);
    builtin!(interp, "replace", replace_fn);
    builtin!(interp, "substr", substr_fn);
    builtin!(interp, "contains", contains_fn);
    builtin!(interp, "find", find_fn);
    builtin!(interp, "starts_with", starts_with_fn);
    builtin!(interp, "ends_with", ends_with_fn);
    builtin!(interp, "append", append_fn);
    builtin!(interp, "sort", sort_fn);
    builtin!(interp, "reverse", reverse_fn);
    builtin!(interp, "sum", sum_fn);
    builtin!(interp, "clamp", clamp_fn);
    builtin!(interp, "choice", choice_fn);
    builtin!(interp, "shuffle", shuffle_fn);
    builtin!(interp, "rand_int", rand_int_fn);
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
    std::io::stdout()
        .flush()
        .map_err(|e| BeCodeError::io(format!("could not write prompt: {}", e)))?;
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .map_err(|e| BeCodeError::io(format!("could not read input: {}", e)))?;
    line = line.trim_end_matches(&['\n', '\r'][..]).to_string();
    Ok(Value::Str(line))
}

fn int_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime(
            "int(value) expects 1 argument",
            interp.current_span,
        ));
    }
    let n = match &args[0] {
        Value::Num(n) => *n,
        Value::Str(s) => s.trim().parse::<f64>().map_err(|_| {
            BeCodeError::runtime(
                format!("cannot convert '{}' to a number", s),
                interp.current_span,
            )
        })?,
        other => {
            return Err(BeCodeError::runtime(
                format!("cannot convert {} to a number", other.type_name()),
                interp.current_span,
            ))
        }
    };
    Ok(Value::Num(n.trunc()))
}

fn float_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime(
            "float(value) expects 1 argument",
            interp.current_span,
        ));
    }
    let n = match &args[0] {
        Value::Num(n) => *n,
        Value::Str(s) => s.trim().parse::<f64>().map_err(|_| {
            BeCodeError::runtime(
                format!("cannot convert '{}' to a number", s),
                interp.current_span,
            )
        })?,
        other => {
            return Err(BeCodeError::runtime(
                format!("cannot convert {} to a number", other.type_name()),
                interp.current_span,
            ))
        }
    };
    Ok(Value::Num(n))
}

fn str_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime(
            "str(value) expects 1 argument",
            interp.current_span,
        ));
    }
    Ok(Value::Str(args[0].to_string()))
}

fn bool_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime(
            "bool(value) expects 1 argument",
            interp.current_span,
        ));
    }
    Ok(Value::Bool(args[0].is_truthy()))
}

fn len_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime(
            "len(value) expects 1 argument",
            interp.current_span,
        ));
    }
    match &args[0] {
        // Count characters, not bytes, so non-ASCII text has the expected length.
        Value::Str(s) => Ok(Value::Num(s.chars().count() as f64)),
        Value::List(items) => Ok(Value::Num(items.len() as f64)),
        other => Err(BeCodeError::runtime(
            format!("len() does not work on {}", other.type_name()),
            interp.current_span,
        )),
    }
}

fn type_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime(
            "type(value) expects 1 argument",
            interp.current_span,
        ));
    }
    Ok(Value::Str(args[0].type_name().to_string()))
}

fn abs_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime(
            "abs(value) expects 1 argument",
            interp.current_span,
        ));
    }
    let n = args[0].as_num(interp.current_span)?;
    Ok(Value::Num(n.abs()))
}

/// Collect numbers from `max` / `min` style arguments: either a single list
/// or any number of separate numbers.
fn numbers_from_args(
    interp: &Interpreter,
    args: &[Value],
    name: &str,
) -> Result<Vec<f64>, BeCodeError> {
    if args.is_empty() {
        return Err(BeCodeError::runtime(
            format!("{} needs at least one number", name),
            interp.current_span,
        ));
    }
    let mut nums = Vec::new();
    if args.len() == 1 {
        if let Value::List(items) = &args[0] {
            for item in items {
                nums.push(item.as_num(interp.current_span)?);
            }
            if nums.is_empty() {
                return Err(BeCodeError::runtime(
                    format!("{} of an empty list", name),
                    interp.current_span,
                ));
            }
            return Ok(nums);
        }
    }
    for arg in args {
        nums.push(arg.as_num(interp.current_span)?);
    }
    Ok(nums)
}

fn max_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    let nums = numbers_from_args(interp, args, "max")?;
    Ok(Value::Num(
        nums.into_iter().fold(f64::NEG_INFINITY, f64::max),
    ))
}

fn min_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    let nums = numbers_from_args(interp, args, "min")?;
    Ok(Value::Num(nums.into_iter().fold(f64::INFINITY, f64::min)))
}

fn round_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime(
            "round(value) expects 1 argument",
            interp.current_span,
        ));
    }
    let n = args[0].as_num(interp.current_span)?;
    Ok(Value::Num(n.round()))
}

fn floor_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime(
            "floor(value) expects 1 argument",
            interp.current_span,
        ));
    }
    let n = args[0].as_num(interp.current_span)?;
    Ok(Value::Num(n.floor()))
}

fn ceil_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime(
            "ceil(value) expects 1 argument",
            interp.current_span,
        ));
    }
    let n = args[0].as_num(interp.current_span)?;
    Ok(Value::Num(n.ceil()))
}

fn sqrt_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 1 {
        return Err(BeCodeError::runtime(
            "sqrt(value) expects 1 argument",
            interp.current_span,
        ));
    }
    let n = args[0].as_num(interp.current_span)?;
    if n < 0.0 {
        return Err(BeCodeError::runtime(
            "sqrt() of a negative number",
            interp.current_span,
        ));
    }
    Ok(Value::Num(n.sqrt()))
}

fn pow_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    if args.len() != 2 {
        return Err(BeCodeError::runtime(
            "pow(base, exp) expects 2 arguments",
            interp.current_span,
        ));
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
        return Err(BeCodeError::runtime(
            "rand_range(min, max) expects 2 arguments",
            interp.current_span,
        ));
    }
    let lo = args[0].as_num(interp.current_span)?;
    let hi = args[1].as_num(interp.current_span)?;
    let t = interp.next_rng();
    Ok(Value::Num(lo + t * (hi - lo)))
}

// ---------------------------------------------------------------------------
// Collections and text helpers
// ---------------------------------------------------------------------------

/// Check that a built-in received an allowed number of arguments.
fn check_args(
    interp: &Interpreter,
    args: &[Value],
    name: &str,
    min: usize,
    max: usize,
) -> Result<(), BeCodeError> {
    if args.len() < min || args.len() > max {
        let expected = if min == max {
            min.to_string()
        } else {
            format!("{} to {}", min, max)
        };
        return Err(BeCodeError::runtime(
            format!(
                "{} expects {} argument(s), got {}",
                name,
                expected,
                args.len()
            ),
            interp.current_span,
        ));
    }
    Ok(())
}

fn range_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "range", 2, 3)?;
    let start = args[0].as_num(interp.current_span)?;
    let end = args[1].as_num(interp.current_span)?;
    let step = if args.len() == 3 {
        args[2].as_num(interp.current_span)?
    } else {
        1.0
    };
    if step == 0.0 {
        return Err(BeCodeError::runtime(
            "range step cannot be zero",
            interp.current_span,
        ));
    }
    let mut items = Vec::new();
    let mut i = start;
    while if step > 0.0 { i < end } else { i > end } {
        if items.len() >= 1_000_000 {
            return Err(BeCodeError::runtime(
                "range produced too many items (limit is 1000000)",
                interp.current_span,
            ));
        }
        items.push(Value::Num(i));
        i += step;
    }
    Ok(Value::List(items))
}

fn upper_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "upper", 1, 1)?;
    let s = args[0].as_str(interp.current_span)?;
    Ok(Value::Str(s.to_uppercase()))
}

fn lower_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "lower", 1, 1)?;
    let s = args[0].as_str(interp.current_span)?;
    Ok(Value::Str(s.to_lowercase()))
}

fn trim_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "trim", 1, 1)?;
    let s = args[0].as_str(interp.current_span)?;
    Ok(Value::Str(s.trim().to_string()))
}

fn split_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "split", 2, 2)?;
    let s = args[0].as_str(interp.current_span)?;
    let sep = args[1].as_str(interp.current_span)?;
    let parts: Vec<Value> = if sep.is_empty() {
        s.chars().map(|c| Value::Str(c.to_string())).collect()
    } else {
        s.split(&sep).map(|p| Value::Str(p.to_string())).collect()
    };
    Ok(Value::List(parts))
}

fn join_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "join", 2, 2)?;
    let items = match &args[0] {
        Value::List(items) => items,
        other => {
            return Err(BeCodeError::runtime(
                format!("join expects a list, got {}", other.type_name()),
                interp.current_span,
            ))
        }
    };
    let sep = args[1].as_str(interp.current_span)?;
    let parts: Vec<String> = items.iter().map(|v| v.to_string()).collect();
    Ok(Value::Str(parts.join(&sep)))
}

fn replace_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "replace", 3, 3)?;
    let s = args[0].as_str(interp.current_span)?;
    let old = args[1].as_str(interp.current_span)?;
    let new = args[2].as_str(interp.current_span)?;
    Ok(Value::Str(s.replace(&old, &new)))
}

fn substr_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "substr", 2, 3)?;
    let s = args[0].as_str(interp.current_span)?;
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len() as f64;
    let mut start = args[1].as_num(interp.current_span)?;
    if start < 0.0 {
        start += len;
    }
    let start = start.clamp(0.0, len) as usize;
    let end = if args.len() == 3 {
        let count = args[2].as_num(interp.current_span)?;
        ((start as f64) + count.max(0.0)).clamp(0.0, len) as usize
    } else {
        chars.len()
    };
    Ok(Value::Str(chars[start..end.max(start)].iter().collect()))
}

fn contains_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "contains", 2, 2)?;
    let found = match &args[0] {
        Value::List(items) => items.contains(&args[1]),
        Value::Str(s) => s.contains(&args[1].as_str(interp.current_span)?),
        other => {
            return Err(BeCodeError::runtime(
                format!("contains expects a list or text, got {}", other.type_name()),
                interp.current_span,
            ))
        }
    };
    Ok(Value::Bool(found))
}

fn find_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "find", 2, 2)?;
    let s = args[0].as_str(interp.current_span)?;
    let sub = args[1].as_str(interp.current_span)?;
    let result = match s.find(&sub) {
        Some(byte) => Value::Num(s[..byte].chars().count() as f64),
        None => Value::Num(-1.0),
    };
    Ok(result)
}

fn starts_with_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "starts_with", 2, 2)?;
    let s = args[0].as_str(interp.current_span)?;
    let prefix = args[1].as_str(interp.current_span)?;
    Ok(Value::Bool(s.starts_with(&prefix)))
}

fn ends_with_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "ends_with", 2, 2)?;
    let s = args[0].as_str(interp.current_span)?;
    let suffix = args[1].as_str(interp.current_span)?;
    Ok(Value::Bool(s.ends_with(&suffix)))
}

fn append_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "append", 2, 2)?;
    let mut items = match &args[0] {
        Value::List(items) => items.clone(),
        other => {
            return Err(BeCodeError::runtime(
                format!("append expects a list, got {}", other.type_name()),
                interp.current_span,
            ))
        }
    };
    items.push(args[1].clone());
    Ok(Value::List(items))
}

fn sort_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "sort", 1, 1)?;
    let mut items = match &args[0] {
        Value::List(items) => items.clone(),
        other => {
            return Err(BeCodeError::runtime(
                format!("sort expects a list, got {}", other.type_name()),
                interp.current_span,
            ))
        }
    };
    if items.iter().all(|v| matches!(v, Value::Num(_))) {
        items.sort_by(|a, b| match (a, b) {
            (Value::Num(x), Value::Num(y)) => x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal),
            _ => std::cmp::Ordering::Equal,
        });
    } else if items.iter().all(|v| matches!(v, Value::Str(_))) {
        items.sort_by(|a, b| match (a, b) {
            (Value::Str(x), Value::Str(y)) => x.cmp(y),
            _ => std::cmp::Ordering::Equal,
        });
    } else {
        return Err(BeCodeError::runtime(
            "sort expects a list of only numbers or only text",
            interp.current_span,
        ));
    }
    Ok(Value::List(items))
}

fn reverse_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "reverse", 1, 1)?;
    match &args[0] {
        Value::List(items) => {
            let mut items = items.clone();
            items.reverse();
            Ok(Value::List(items))
        }
        Value::Str(s) => Ok(Value::Str(s.chars().rev().collect())),
        other => Err(BeCodeError::runtime(
            format!("reverse expects a list or text, got {}", other.type_name()),
            interp.current_span,
        )),
    }
}

fn sum_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "sum", 1, 1)?;
    let items = match &args[0] {
        Value::List(items) => items,
        other => {
            return Err(BeCodeError::runtime(
                format!("sum expects a list, got {}", other.type_name()),
                interp.current_span,
            ))
        }
    };
    let mut total = 0.0;
    for item in items {
        total += item.as_num(interp.current_span)?;
    }
    Ok(Value::Num(total))
}

fn clamp_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "clamp", 3, 3)?;
    let x = args[0].as_num(interp.current_span)?;
    let low = args[1].as_num(interp.current_span)?;
    let high = args[2].as_num(interp.current_span)?;
    if low > high {
        return Err(BeCodeError::runtime(
            "clamp(x, low, high) needs low to be less than or equal to high",
            interp.current_span,
        ));
    }
    Ok(Value::Num(x.clamp(low, high)))
}

fn choice_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "choice", 1, 1)?;
    let items = match &args[0] {
        Value::List(items) => items,
        other => {
            return Err(BeCodeError::runtime(
                format!("choice expects a list, got {}", other.type_name()),
                interp.current_span,
            ))
        }
    };
    if items.is_empty() {
        return Err(BeCodeError::runtime(
            "choice cannot pick from an empty list",
            interp.current_span,
        ));
    }
    let i = (interp.next_rng() * items.len() as f64) as usize;
    Ok(items[i.min(items.len() - 1)].clone())
}

fn shuffle_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "shuffle", 1, 1)?;
    let mut items = match &args[0] {
        Value::List(items) => items.clone(),
        other => {
            return Err(BeCodeError::runtime(
                format!("shuffle expects a list, got {}", other.type_name()),
                interp.current_span,
            ))
        }
    };
    // Fisher-Yates: swap each item with a random earlier one.
    for i in (1..items.len()).rev() {
        let j = (interp.next_rng() * (i + 1) as f64) as usize;
        items.swap(i, j.min(i));
    }
    Ok(Value::List(items))
}

fn rand_int_fn(interp: &mut Interpreter, args: &[Value]) -> Result<Value, BeCodeError> {
    check_args(interp, args, "rand_int", 2, 2)?;
    let low = args[0].as_num(interp.current_span)?.ceil();
    let high = args[1].as_num(interp.current_span)?.floor();
    if low > high {
        return Err(BeCodeError::runtime(
            "rand_int(low, high) needs low to be less than or equal to high",
            interp.current_span,
        ));
    }
    let n = low + (interp.next_rng() * (high - low + 1.0)).floor();
    Ok(Value::Num(n.min(high)))
}
