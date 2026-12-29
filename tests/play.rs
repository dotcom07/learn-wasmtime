//! `cargo play`: one mission for each part of the series.
//!
//! Each mission runs our runtime as a separate process, because it may crash, and compares its
//! output with the real Wasmtime. A mission opens when the one before it passes.
//!
//! From Part 2, the runtime is called like this, with one argument for each function call:
//!
//!     mini-wasmtime [--pulley] gcd.wasm "gcd 12 18" "gcd 7 7"
//!
//! It prints each result or trap on its own line. `print` writes to standard output, and `read`
//! reads a line from standard input.

mod common;

use std::io::Write;
use std::process::{Command, Stdio, exit};

/// Parts that are finished. `cargo test` fails if one of them stops working.
const FINISHED: usize = 1;

/// A program, the calls to make, and its standard input.
type Check = (&'static str, &'static [&'static str], &'static str);

const RUN: &[&str] = &["run"; 3];
const SUM: &[&str] = &[
    "sum 0 4",
    "sum 65532 1",
    "sum 65532 2",
    "grow 1",
    "sum 65532 2",
];
const DIV: &[&str] = &["div 6 3", "div 1 0", "div -2147483648 -1", "div -7 2"];
const FIB: Check = ("fib", &["fib 1", "fib 20"], "");

/// The tests of a mission without checks are added together with its part.
#[rustfmt::skip]
const MISSIONS: [(&str, &[Check]); 32] = [
    ("add: run a function of two instructions", &[]),
    ("add: find the function in the binary file", &[("add", &["add 2 3", "add 2147483647 1"], "")]),
    ("mul_add: use the result of one instruction in the next", &[("mul_add", &["mul_add 2 3 4"], "")]),
    ("gcd: jump to another instruction", &[("gcd", &["gcd 12 18", "gcd 18 12", "gcd 7 7"], "")]),
    ("fib: call a function from itself", &[FIB]),
    ("fib, mul_add: call functions with different parameters", &[]),
    ("counter: keep a value between calls", &[("counter", &["next"; 3], "")]),
    ("counter: run two copies with separate values", &[]),
    ("counter: free the instances at the right time", &[]),
    ("counter: load it 10,000 times and free the memory", &[]),
    ("call_triple: call a Rust function from Wasm", &[("call_triple", &["call_triple 5"], "")]),
    ("apply: call a function that is chosen at runtime", &[("apply", &["apply 0 5", "apply 1 5", "apply 2 5", "apply 3 5"], "")]),
    ("div: handle division by zero without crashing the runtime", &[("div", DIV, "")]),
    ("sum: read an array and catch out-of-bounds access", &[("sum", SUM, "")]),
    ("sum: let the CPU catch out-of-bounds access", &[]),
    ("sum: translate Wasm into CLIF", &[]),
    ("sum: remove unnecessary calculations", &[]),
    ("sum: choose ARM64 instructions for CLIF", &[]),
    ("sum: keep values in registers instead of the stack", &[]),
    ("add: run a function without machine code", &[("add", &["add 2 3"], "")]),
    ("fib: reuse the compiler for a virtual machine", &[FIB]),
    ("sum, div, call_triple: get the same results as machine code", &[("sum", SUM, ""), ("div", DIV, ""), ("call_triple", &["call_triple 5"], "")]),
    ("sum: reduce the cost of each instruction", &[]),
    ("tick: run two programs on one thread", &[]),
    ("counter: create 10,000 instances quickly", &[]),
    ("cat: read only the files we allow", &[]),
    ("greet: pass a string to a Wasm function", &[]),
    ("list: free a linked list that is no longer used", &[]),
    ("calc: compute (1 + 2) * 3, and survive 1 / 0", &[("calc", RUN, "(1 + 2) * 3\n1 / 0\n7 - 10\n")]),
    ("life: draw each generation in the terminal", &[("life", &["set 1 0", "set 2 1", "set 0 2", "set 1 2", "set 2 2", "run", "run"], "")]),
    ("bf: run an interpreter on our interpreter", &[("bf", &["run"], "++++++++[>++++[>++<-]>+<<-]>>.+.\n")]),
    ("calc, life, bf: take turns on one thread", &[]),
];

/// Runs our runtime and returns its output, or how it crashed.
fn ours(args: &[&str], input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mini-wasmtime"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // A runtime that does not read its input may exit first. That is not an error.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let output = child.wait_with_output().unwrap();
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    if !output.status.success() {
        text += &format!("(crashed, {})\n", output.status);
    }
    text
}

fn play(part: usize, checks: &[Check]) -> Result<(), String> {
    if part == 1 {
        // This runtime has only one function, and it takes no arguments.
        let output = ours(&[], "");
        let passed = output.lines().any(|line| line == "2 + 3 = 5");
        return passed.then_some(()).ok_or(output);
    }
    if checks.is_empty() {
        return Err("The test is not written yet.\n".into());
    }
    for (program, calls, input) in checks {
        let wasm = common::build(program);
        let mut args = vec![wasm.to_str().unwrap()];
        args.extend(*calls);
        if matches!(part, 20..=23 | 31) {
            args.insert(0, "--pulley");
        }
        let (expected, output) = (common::run(&wasm, calls, input), ours(&args, input));
        if output != expected {
            let calls = calls.join(", ");
            return Err(format!(
                "{program}: {calls}\nexpected:\n{}\nour output:\n{}",
                expected.trim_end(),
                output.trim_end()
            ));
        }
    }
    Ok(())
}

fn main() {
    let mut passed = 0;
    for (i, (goal, checks)) in MISSIONS.iter().enumerate() {
        let part = i + 1;
        if passed < i {
            println!("🔒 {part:02} {goal}");
            continue;
        }
        match play(part, checks) {
            Ok(()) => {
                passed = part;
                println!("✅ {part:02} {goal}");
            }
            Err(why) => {
                println!("👉 {part:02} {goal}");
                why.lines().for_each(|line| println!("      {line}"));
            }
        }
    }
    println!("\n{passed} / {} missions passed", MISSIONS.len());
    if passed < FINISHED {
        exit(1);
    }
}
