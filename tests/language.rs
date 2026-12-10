//! End-to-end tests for the BeCode language.
//!
//! Each test writes a small `.bc` program to a temporary file, runs the real
//! `becode` binary on it, and checks the output. This exercises the whole
//! pipeline (lexer, parser, interpreter) exactly like a user would.

use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Run `code`, feeding `input` to the program's standard input.
/// Returns (stdout, stderr, success).
fn run_with_input(code: &str, input: &str) -> (String, String, bool) {
    let path = std::env::temp_dir().join(format!(
        "becode_test_{}_{}.bc",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&path, code).expect("could not write test program");

    let mut child = Command::new(env!("CARGO_BIN_EXE_becode"))
        .arg(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("could not start becode");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(input.as_bytes())
        .expect("could not write stdin");

    let out = child.wait_with_output().expect("could not run becode");
    let _ = std::fs::remove_file(&path);
    (
        String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
        String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n"),
        out.status.success(),
    )
}

fn run(code: &str) -> (String, String, bool) {
    run_with_input(code, "")
}

/// Run a program that is expected to succeed and return its output.
fn ok(code: &str) -> String {
    let (stdout, stderr, success) = run(code);
    assert!(success, "program failed:\n{}\n{}", stderr, stdout);
    stdout
}

/// Run a program that is expected to fail and return its error message.
fn err(code: &str) -> String {
    let (stdout, stderr, success) = run(code);
    assert!(
        !success,
        "program should have failed but printed:\n{}",
        stdout
    );
    stderr
}

#[test]
fn arithmetic_and_precedence() {
    assert_eq!(
        ok("print 1 + 2 * 3\nprint (1 + 2) * 3\nprint 2 ** 3 ** 2\n"),
        "7\n9\n512\n"
    );
}

#[test]
fn numbers_print_without_trailing_zero() {
    assert_eq!(ok("print 3.0\nprint 7 / 2\nprint 1.5e2\n"), "3\n3.5\n150\n");
}

#[test]
fn text_joins_with_any_value() {
    assert_eq!(
        ok("n is 5\nprint \"n = \" + n\nprint \"ok: \" + true\n"),
        "n = 5\nok: true\n"
    );
}

#[test]
fn comparisons_work_symbolically_and_in_words() {
    assert_eq!(
        ok("print 2 < 3\nprint 3 is greater than 2\nprint 2 is less than or equal to 2\n"),
        "true\ntrue\ntrue\n"
    );
}

#[test]
fn plain_is_means_equality() {
    assert_eq!(
        ok("x is 5\nif x is 5 then print \"five\" end\nif x is 6 then print \"six\" end\n"),
        "five\n"
    );
}

#[test]
fn inline_blocks_and_otherwise() {
    assert_eq!(
        ok("x is 2\nif x is 1 then print \"one\" otherwise print \"other\" end\n"),
        "other\n"
    );
}

#[test]
fn elif_chain() {
    let program = "\
score is 85
if score is greater than 90 then
    print \"A\"
elif score is greater than 80 then
    print \"B\"
else
    print \"C\"
end
";
    assert_eq!(ok(program), "B\n");
}

#[test]
fn counted_for_loops() {
    assert_eq!(
        ok("for i from 1 to 3 then print i end\nfor i from 10 to 1 step -5 then print i end\n"),
        "1\n2\n3\n10\n5\n"
    );
}

#[test]
fn for_each_over_list_and_text() {
    assert_eq!(
        ok("for n in [1, 2] then print n end\nfor c in \"ab\" then print c end\n"),
        "1\n2\na\nb\n"
    );
}

#[test]
fn break_and_continue() {
    let program = "\
for i from 1 to 10 then
    if i % 2 is 0 then continue end
    if i is greater than 5 then break end
    print i
end
";
    assert_eq!(ok(program), "1\n3\n5\n");
}

#[test]
fn while_loop_with_break() {
    let program = "\
n is 0
while true then
    n += 1
    if n is 3 then break end
end
print n
";
    assert_eq!(ok(program), "3\n");
}

#[test]
fn list_indexing_and_assignment() {
    let program = "\
nums is [10, 20, 30]
print nums[0]
print nums[-1]
nums[1] is 99
nums[1] += 1
print nums
";
    assert_eq!(ok(program), "10\n30\n[10, 100, 30]\n");
}

#[test]
fn nested_index_assignment() {
    let program = "\
grid is [[1, 2], [3, 4]]
grid[0][1] is 9
print grid
";
    assert_eq!(ok(program), "[[1, 9], [3, 4]]\n");
}

#[test]
fn text_indexing_uses_characters() {
    assert_eq!(ok("s is \"héllo\"\nprint s[1]\nprint len(s)\n"), "é\n5\n");
}

#[test]
fn functions_and_recursion() {
    let program = "\
define fact(n) then
    if n is less than or equal to 1 then return 1 end
    return n * fact(n - 1)
end
print fact(6)
";
    assert_eq!(ok(program), "720\n");
}

#[test]
fn closures_keep_their_state() {
    let program = "\
define make_counter() then
    count is 0
    define bump() then
        count += 1
        return count
    end
    return bump
end
c is make_counter()
print c()
print c()
";
    assert_eq!(ok(program), "1\n2\n");
}

#[test]
fn calls_without_parentheses() {
    assert_eq!(
        ok("define add(a, b) then\n    return a + b\nend\nprint add 2 3\nprint max 4 9\n"),
        "5\n9\n"
    );
}

#[test]
fn and_or_short_circuit() {
    // `missing` would be a runtime error if it were evaluated.
    assert_eq!(
        ok("print false and missing\nprint true or missing\n"),
        "false\ntrue\n"
    );
}

#[test]
fn input_reads_a_line() {
    let (stdout, stderr, success) =
        run_with_input("name is input \"Name? \"\nprint \"Hi \" + name\n", "Ada\n");
    assert!(success, "{}", stderr);
    assert_eq!(stdout, "Name? Hi Ada\n");
}

#[test]
fn text_helpers() {
    assert_eq!(
        ok("print upper(\"a\")\nprint trim(\"  x  \")\nprint join(split(\"a,b\", \",\"), \"-\")\nprint substr(\"abcdef\", 1, 3)\nprint find(\"hello\", \"ll\")\n"),
        "A\nx\na-b\nbcd\n2\n"
    );
}

#[test]
fn list_helpers() {
    assert_eq!(
        ok("print sort([3, 1, 2])\nprint reverse([1, 2])\nprint sum([1, 2, 3])\nprint append([1], 2)\nprint range(0, 3)\n"),
        "[1, 2, 3]\n[2, 1]\n6\n[1, 2]\n[0, 1, 2]\n"
    );
}

#[test]
fn blank_lines_and_comments_keep_indentation() {
    let program = "\
if true then
    # a comment

    print \"ok\"
end
";
    assert_eq!(ok(program), "ok\n");
}

#[test]
fn runtime_error_points_at_the_right_line() {
    let message = err("x is 1\nif x is 1 then\n    print nope\nend\n");
    assert!(message.contains("line 3"), "{}", message);
    assert!(message.contains("nope"), "{}", message);
}

#[test]
fn error_message_shows_the_source_line() {
    let message = err("x is 1\nprint nope\n");
    assert!(message.contains("print nope"), "{}", message);
    assert!(message.contains("^"), "{}", message);
}

#[test]
fn more_number_and_random_helpers() {
    assert_eq!(
        ok("print max([3, 9, 4])\nprint min(5, 2, 8)\nprint clamp(12, 0, 10)\nprint rand_int(1, 1)\n"),
        "9\n2\n10\n1\n"
    );
    assert_eq!(
        ok("print contains([1, 2, 3], choice([1, 2, 3]))\nprint len(shuffle([1, 2, 3]))\n"),
        "true\n3\n"
    );
}

#[test]
fn out_of_range_index_reports_length() {
    let message = err("nums is [1, 2]\nprint nums[5]\n");
    assert!(message.contains("line 2"), "{}", message);
    assert!(message.contains("out of range"), "{}", message);
}

#[test]
fn division_by_zero_is_an_error() {
    assert!(err("print 1 / 0\n").contains("division by zero"));
}

#[test]
fn zero_step_is_an_error() {
    assert!(err("for i from 1 to 3 step 0 then print i end\n").contains("step"));
}

#[test]
fn return_outside_a_function_is_an_error() {
    assert!(err("return 1\n").contains("return"));
}

#[test]
fn break_outside_a_loop_is_an_error() {
    assert!(err("break\n").contains("break"));
}

#[test]
fn tabs_for_indentation_are_rejected() {
    let message = err("if true then\n\tprint 1\nend\n");
    assert!(message.contains("tabs"), "{}", message);
}

#[test]
fn too_much_recursion_is_reported() {
    let program = "\
define forever(n) then
    return forever(n + 1)
end
forever(0)
";
    assert!(err(program).contains("recursion"));
}
