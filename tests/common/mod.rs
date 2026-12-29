//! Builds the programs and runs them on the real Wasmtime.

use std::io::{BufRead, Cursor};
use std::path::{Path, PathBuf};
use std::process::Command;
use wasmtime::*;

/// Builds `programs/<name>.wat` or `programs/<name>.rs` and returns the path of the `.wasm` file.
pub fn build(name: &str) -> PathBuf {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("programs");
    let wasm = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.wasm"));
    let wat = programs.join(format!("{name}.wat"));
    if wat.exists() {
        std::fs::write(&wasm, wat::parse_file(wat).unwrap()).unwrap();
        return wasm;
    }
    // `mvp` keeps the number of different instructions small.
    let status = Command::new("rustc")
        .args(["--edition=2024", "--target=wasm32-unknown-unknown"])
        .args(["-Copt-level=2", "-Cpanic=abort", "-Cstrip=symbols"])
        .args(["-Ctarget-cpu=mvp", "-o"])
        .arg(&wasm)
        .arg(programs.join(format!("{name}.rs")))
        .status()
        .unwrap();
    assert!(
        status.success(),
        "cannot build {name}.rs. Did you run `rustup target add wasm32-unknown-unknown`?"
    );
    wasm
}

struct Host {
    input: Cursor<Vec<u8>>,
    output: Vec<u8>,
}

fn memory<'a>(caller: &'a mut Caller<'_, Host>, at: u32, len: u32) -> Result<&'a mut [u8]> {
    let memory = caller.get_export("memory").unwrap().into_memory().unwrap();
    let bytes = memory.data_mut(caller).get_mut(at as usize..);
    let bytes = bytes.and_then(|b| b.get_mut(..len as usize));
    bytes.ok_or(Trap::MemoryOutOfBounds.into())
}

/// Calls functions of one instance. Each call is a name and its arguments, such as `gcd 12 18`.
/// Returns what the program printed, and a line for each result or trap.
pub fn run(wasm: &Path, calls: &[&str], input: &str) -> String {
    let engine = Engine::default();
    let mut linker = Linker::<Host>::new(&engine);
    linker.func_wrap("host", "triple", |x: i32| x * 3).unwrap();
    let print = |mut caller: Caller<'_, Host>, at: u32, len: u32| -> Result<()> {
        let text = memory(&mut caller, at, len)?.to_vec();
        caller.data_mut().output.extend(text);
        Ok(())
    };
    linker.func_wrap("host", "print", print).unwrap();
    let read = |mut caller: Caller<'_, Host>, at: u32, len: u32| -> Result<u32> {
        let mut line = Vec::new();
        caller.data_mut().input.read_until(b'\n', &mut line)?;
        let line = line.strip_suffix(b"\n").unwrap_or(&line);
        let len = line.len().min(len as usize);
        memory(&mut caller, at, len as u32)?.copy_from_slice(&line[..len]);
        Ok(len as u32)
    };
    linker.func_wrap("host", "read", read).unwrap();

    let host = Host {
        input: Cursor::new(input.into()),
        output: Vec::new(),
    };
    let mut store = Store::new(&engine, host);
    let module = Module::from_file(&engine, wasm).unwrap();
    let instance = linker.instantiate(&mut store, &module).unwrap();
    for call in calls {
        let mut words = call.split_whitespace();
        let func = instance
            .get_func(&mut store, words.next().unwrap())
            .unwrap();
        let args: Vec<_> = words.map(|w| Val::I32(w.parse().unwrap())).collect();
        let mut results = vec![Val::I32(0); func.ty(&store).results().len()];
        let line = match func.call(&mut store, &args, &mut results) {
            Ok(()) => results
                .iter()
                .map(|r| format!("{}\n", r.unwrap_i32()))
                .collect(),
            Err(e) => format!("{}\n", e.downcast_ref::<Trap>().unwrap()),
        };
        store.data_mut().output.extend(line.into_bytes());
    }
    String::from_utf8_lossy(&store.data().output).into_owned()
}
