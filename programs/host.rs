// What the Rust programs share. They have no standard library: the host provides `print` and `read`.
#[link(wasm_import_module = "host")]
unsafe extern "C" {
    #[link_name = "print"]
    fn host_print(at: *const u8, len: usize);
    #[link_name = "read"]
    fn host_read(at: *mut u8, len: usize) -> usize;
}

pub fn print(text: &[u8]) {
    unsafe { host_print(text.as_ptr(), text.len()) }
}

/// Reads one line, without the line break.
#[allow(dead_code)]
pub fn read(buffer: &mut [u8]) -> &[u8] {
    let len = unsafe { host_read(buffer.as_mut_ptr(), buffer.len()) };
    &buffer[..len]
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}
