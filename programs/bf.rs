// Part 31. Reads a Brainfuck program and runs it: an interpreter that runs on our interpreter.
#![no_std]
#![no_main]
mod host;

static mut TAPE: [u8; 30_000] = [0; 30_000];

/// Moves from a bracket to the one that matches it.
fn matching(code: &[u8], mut at: usize, step: isize) -> usize {
    let mut depth = 0;
    loop {
        match code[at] {
            b'[' => depth += 1,
            b']' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return at;
        }
        at = at.wrapping_add_signed(step);
    }
}

#[unsafe(no_mangle)]
extern "C" fn run() {
    let tape = unsafe { &mut *&raw mut TAPE };
    tape.fill(0);
    let mut buffer = [0; 4096];
    let code = host::read(&mut buffer);
    let (mut at, mut cell) = (0, 0usize);
    while at < code.len() {
        match code[at] {
            b'>' => cell += 1,
            b'<' => cell = cell.wrapping_sub(1),
            b'+' => tape[cell] = tape[cell].wrapping_add(1),
            b'-' => tape[cell] = tape[cell].wrapping_sub(1),
            b'.' => host::print(&tape[cell..=cell]),
            b'[' if tape[cell] == 0 => at = matching(code, at, 1),
            b']' if tape[cell] != 0 => at = matching(code, at, -1),
            _ => {}
        }
        at += 1;
    }
}
