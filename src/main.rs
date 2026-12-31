//! A minimal runtime. It finds a function in a `.wasm` file (Part 2), copies its machine code
//! into memory, makes it executable, and calls it (Part 1).

mod parse;

use parse::{I32, WasmFile};
use std::ffi::c_void;
use std::{env, fs, io, mem, ptr};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[cfg(not(all(target_arch = "aarch64", target_os = "macos")))]
compile_error!("this program contains ARM64 machine code and runs on Apple silicon Macs only");

/// Stands in for a Wasm compiler. It knows the Wasm code of `add` only.
fn compile(body: &[u8]) -> Result<Vec<u32>> {
    match body {
        // no local variables, local.get 0, local.get 1, i32.add, end
        [0x00, 0x20, 0x00, 0x20, 0x01, 0x6a, 0x0b]
        // The Rust compiler puts local.get 1 first.
        | [0x00, 0x20, 0x01, 0x20, 0x00, 0x6a, 0x0b] => Ok(vec![
            0x0b01_0000, // add w0, w0, w1
            0xd65f_03c0, // ret
        ]),
        _ => Err("cannot compile this function yet".into()),
    }
}

unsafe extern "C" {
    fn sys_icache_invalidate(start: *mut c_void, len: usize);
}

/// Copies machine code into newly allocated memory and makes it executable.
/// The memory is never freed: it stays mapped until the process exits.
fn publish(code: &[u32]) -> io::Result<*const c_void> {
    let len = mem::size_of_val(code);
    unsafe {
        // 1. Allocate a readable and writable page.
        let page = libc::mmap(
            ptr::null_mut(),
            len,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANON,
            -1,
            0,
        );
        if page == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        // 2. Copy the machine code into the page.
        ptr::copy_nonoverlapping(code.as_ptr(), page.cast(), code.len());
        // 3. Clear stale contents from the instruction cache.
        sys_icache_invalidate(page, len);
        // 4. Change the permissions from read-write to read-execute.
        if libc::mprotect(page, len, libc::PROT_READ | libc::PROT_EXEC) != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(page)
    }
}

fn call_add(code: *const c_void, a: i32, b: i32) -> i32 {
    // The Rust compiler cannot check that this type matches the machine code.
    let add: extern "C" fn(i32, i32) -> i32 = unsafe { mem::transmute(code) };
    add(a, b)
}

/// Runs one call, such as `add 2 3`.
fn run(file: &WasmFile, call: &str) -> Result<i32> {
    let mut words = call.split_whitespace();
    let name = words.next().ok_or("no function name")?;
    let function = file.find(name).ok_or(format!("no function named {name}"))?;
    // `call_add` is only correct for this type.
    if function.params != [I32, I32] || function.results != [I32] {
        return Err("only (i32, i32) -> i32 is supported".into());
    }
    let args: Vec<i32> = words.map(|w| Ok(w.parse()?)).collect::<Result<_>>()?;
    let [a, b] = args[..] else {
        return Err(format!("{name} takes 2 arguments").into());
    };
    let code = publish(&compile(function.body)?)?;
    Ok(call_add(code, a, b))
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [path, calls @ ..] = &args[..] else {
        return Err("usage: mini-wasmtime add.wasm \"add 2 3\"".into());
    };
    let bytes = fs::read(path)?;
    let file = WasmFile::parse(&bytes)?;
    for call in calls {
        println!("{}", run(&file, call)?);
    }
    Ok(())
}
