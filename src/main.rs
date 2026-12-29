//! Part 1: a minimal runtime.
//! It copies two instructions into memory, makes them executable, and calls them.

use std::ffi::c_void;
use std::{io, mem, ptr};

#[cfg(not(all(target_arch = "aarch64", target_os = "macos")))]
compile_error!("this program contains ARM64 machine code and runs on Apple silicon Macs only");

/// Stands in for a Wasm compiler. Returns the machine code for
/// `(func (param i32 i32) (result i32) local.get 0 local.get 1 i32.add)`
fn compile_add() -> Vec<u32> {
    vec![
        0x0b01_0000, // add w0, w0, w1
        0xd65f_03c0, // ret
    ]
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

fn main() -> io::Result<()> {
    let code = publish(&compile_add())?;
    println!("code at {code:p}");
    println!("2 + 3 = {}", call_add(code, 2, 3));
    Ok(())
}

#[test]
fn add_wraps_like_wasm() {
    let code = publish(&compile_add()).unwrap();
    assert_eq!(call_add(code, 2, 3), 5);
    assert_eq!(call_add(code, i32::MAX, 1), i32::MIN);
}
