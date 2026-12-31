//! Each program in `programs/` must do what the series says it does.
//! The real Wasmtime is the judge.

mod common;

use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use wasmtime::*;
use wasmtime_wasi::{FsPerms, WasiCtxBuilder, p1, p2::pipe::MemoryOutputPipe};

fn module(engine: &Engine, name: &str) -> Module {
    let path = format!("{}/programs/{name}.wat", env!("CARGO_MANIFEST_DIR"));
    Module::from_file(engine, path).unwrap()
}

fn instance(name: &str) -> (Store<()>, Instance) {
    let engine = Engine::default();
    let mut store = Store::new(&engine, ());
    let mut linker = Linker::new(&engine);
    linker.func_wrap("host", "triple", |x: i32| x * 3).unwrap();
    let instance = linker
        .instantiate(&mut store, &module(&engine, name))
        .unwrap();
    (store, instance)
}

fn call<P: WasmParams, R: WasmResults>(
    s: &mut Store<()>,
    i: &Instance,
    name: &str,
    args: P,
) -> Result<R> {
    i.get_typed_func::<P, R>(&mut *s, name)?.call(s, args)
}

fn trap<R: std::fmt::Debug>(result: Result<R>) -> Trap {
    *result.unwrap_err().downcast_ref::<Trap>().unwrap()
}

#[test]
fn arithmetic() {
    let (mut s, i) = instance("add");
    assert_eq!(call::<_, i32>(&mut s, &i, "add", (2, 3)).unwrap(), 5);
    let (mut s, i) = instance("mul_add");
    assert_eq!(
        call::<_, i32>(&mut s, &i, "mul_add", (2, 3, 4)).unwrap(),
        10
    );
    let (mut s, i) = instance("max");
    let mut max = |a: i32, b: i32| call::<_, i32>(&mut s, &i, "max", (a, b)).unwrap();
    assert_eq!([max(3, 5), max(5, 3), max(-1, 1)], [5, 5, 1]);
    let (mut s, i) = instance("fib");
    assert_eq!(call::<_, i32>(&mut s, &i, "fib", 10).unwrap(), 55);
}

#[test]
fn counter_state_is_per_instance() {
    let engine = Engine::default();
    let module = module(&engine, "counter");
    let mut s = Store::new(&engine, ());
    let a = Instance::new(&mut s, &module, &[]).unwrap();
    let b = Instance::new(&mut s, &module, &[]).unwrap();
    let mut next = |i| call::<_, i32>(&mut s, i, "next", ()).unwrap();
    assert_eq!([next(&a), next(&a), next(&b)], [1, 2, 1]);
}

#[test]
fn gcd_loops_until_the_numbers_are_equal() {
    let (mut s, i) = instance("gcd");
    let mut gcd = |a: i32, b: i32| call::<_, i32>(&mut s, &i, "gcd", (a, b)).unwrap();
    assert_eq!([gcd(12, 18), gcd(18, 12), gcd(7, 7)], [6, 6, 7]);
}

#[test]
fn call_triple_calls_the_host() {
    let (mut s, i) = instance("call_triple");
    assert_eq!(call::<_, i32>(&mut s, &i, "call_triple", 5).unwrap(), 16);
}

#[test]
fn apply_chooses_a_function_and_checks_it() {
    let (mut s, i) = instance("apply");
    let mut apply = |slot| call::<_, i32>(&mut s, &i, "apply", (slot, 5));
    assert_eq!(apply(0).unwrap(), 10);
    assert_eq!(apply(1).unwrap(), 15);
    assert_eq!(trap(apply(2)), Trap::BadSignature);
    assert_eq!(trap(apply(3)), Trap::TableOutOfBounds);
}

#[test]
fn sum_reads_memory_up_to_its_end() {
    let (mut s, i) = instance("sum");
    let memory = i.get_memory(&mut s, "memory").unwrap();
    for (n, value) in [10i32, 20, 30].into_iter().enumerate() {
        memory.write(&mut s, n * 4, &value.to_le_bytes()).unwrap();
    }
    assert_eq!(call::<_, i32>(&mut s, &i, "sum", (0, 3)).unwrap(), 60);
    assert_eq!(call::<_, i32>(&mut s, &i, "sum", (65532, 1)).unwrap(), 0);
    assert_eq!(
        trap(call::<_, i32>(&mut s, &i, "sum", (65532, 2))),
        Trap::MemoryOutOfBounds
    );
    assert_eq!(call::<_, i32>(&mut s, &i, "grow", 1).unwrap(), 1);
    assert_eq!(call::<_, i32>(&mut s, &i, "sum", (65532, 2)).unwrap(), 0);
}

#[test]
fn div_traps_and_the_host_survives() {
    let (mut s, i) = instance("div");
    assert_eq!(
        trap(call::<_, i32>(&mut s, &i, "div", (1, 0))),
        Trap::IntegerDivisionByZero
    );
    assert_eq!(
        trap(call::<_, i32>(&mut s, &i, "div", (i32::MIN, -1))),
        Trap::IntegerOverflow
    );
    assert_eq!(call::<_, i32>(&mut s, &i, "div", (6, 3)).unwrap(), 2);
}

/// Pending once, then ready: the shortest possible wait.
struct Pause(bool);
impl Future for Pause {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if std::mem::replace(&mut self.0, true) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

#[test]
fn ticks_of_two_programs_interleave_on_one_thread() {
    let engine = Engine::default();
    let module = module(&engine, "tick");
    let log = Arc::new(Mutex::new(Vec::new()));
    let task = |id: char| {
        let (engine, module, log) = (engine.clone(), module.clone(), log.clone());
        async move {
            let mut linker = Linker::new(&engine);
            linker
                .func_wrap_async("host", "tick", move |_, (n,): (i32,)| {
                    log.lock().unwrap().push((id, n));
                    Box::new(Pause(false))
                })
                .unwrap();
            let mut store = Store::new(&engine, ());
            let i = linker.instantiate_async(&mut store, &module).await.unwrap();
            let run = i.get_typed_func::<i32, ()>(&mut store, "run").unwrap();
            run.call_async(&mut store, 3).await.unwrap();
        }
    };
    let (mut a, mut b) = (pin!(task('a')), pin!(task('b')));
    let mut cx = Context::from_waker(Waker::noop());
    let (mut a_done, mut b_done) = (false, false);
    while !(a_done && b_done) {
        a_done = a_done || a.as_mut().poll(&mut cx).is_ready();
        b_done = b_done || b.as_mut().poll(&mut cx).is_ready();
    }
    assert_eq!(
        *log.lock().unwrap(),
        [('a', 3), ('b', 3), ('a', 2), ('b', 2), ('a', 1), ('b', 1)]
    );
}

#[test]
fn cat_reads_only_inside_the_allowed_directory() {
    let root = std::env::temp_dir().join(format!("mini-wasmtime-cat-{}", std::process::id()));
    std::fs::create_dir_all(root.join("open")).unwrap();
    std::fs::write(root.join("open/hello.txt"), "hi there").unwrap();
    std::fs::write(root.join("secret.txt"), "no").unwrap();

    let engine = Engine::default();
    let mut linker = Linker::new(&engine);
    p1::add_to_linker_sync(&mut linker, |ctx: &mut p1::WasiP1Ctx| ctx).unwrap();
    let stdout = MemoryOutputPipe::new(1024);
    let ctx = WasiCtxBuilder::new()
        .stdout(stdout.clone())
        .preopened_dir(root.join("open"), ".", FsPerms::ReadOnly)
        .unwrap()
        .build_p1();
    let mut store = Store::new(&engine, ctx);
    let i = linker
        .instantiate(&mut store, &module(&engine, "cat"))
        .unwrap();
    let memory = i.get_memory(&mut store, "memory").unwrap();
    let cat = i
        .get_typed_func::<(i32, i32), i32>(&mut store, "cat")
        .unwrap();
    let mut run = |name: &str| {
        memory.write(&mut store, 64, name.as_bytes()).unwrap();
        cat.call(&mut store, (64, name.len() as i32)).unwrap()
    };
    let (allowed, refused) = (run("hello.txt"), run("../secret.txt"));
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(allowed, 0);
    assert_ne!(refused, 0);
    assert_eq!(stdout.contents(), "hi there");
}

#[test]
fn greet_passes_strings_through_memory() {
    let (mut s, i) = instance("greet");
    let memory = i.get_memory(&mut s, "memory").unwrap();
    let name = "world";
    let at: i32 = call(&mut s, &i, "alloc", name.len() as i32).unwrap();
    memory.write(&mut s, at as usize, name.as_bytes()).unwrap();
    let (at, len): (i32, i32) = call(&mut s, &i, "greet", (at, name.len() as i32)).unwrap();
    assert_eq!(
        &memory.data(&s)[at as usize..][..len as usize],
        b"Hello, world"
    );
}

#[test]
fn list_forgets_its_nodes() {
    let (mut s, i) = instance("list");
    for n in 1..=3 {
        call::<_, ()>(&mut s, &i, "push", n).unwrap();
    }
    assert_eq!(call::<_, i32>(&mut s, &i, "sum", ()).unwrap(), 6);
    call::<_, ()>(&mut s, &i, "clear", ()).unwrap();
    assert_eq!(call::<_, i32>(&mut s, &i, "sum", ()).unwrap(), 0);
}

#[test]
fn calc_survives_bad_expressions() {
    let input = "(1 + 2) * 3\n1 / 0\n2 +\n7 - 10 / 4 - 100\n";
    assert_eq!(
        common::run(&common::build("calc"), &["run"; 4], input),
        "9\nwasm trap: wasm `unreachable` instruction executed\n\
         wasm trap: wasm `unreachable` instruction executed\n-95\n"
    );
}

#[test]
fn life_moves_a_glider() {
    let mut calls = vec!["set 1 0", "set 2 1", "set 0 2", "set 1 2", "set 2 2"];
    calls.extend(["run"; 4]);
    let output = common::run(&common::build("life"), &calls, "");
    let grid: Vec<&str> = output.lines().skip(3 * 20).collect();
    let row = |start: &str| format!("{start:.<40}");
    let glider = [".", "..#", "...#", ".###", "."].map(row);
    assert_eq!(grid[..5], glider);
    assert_eq!(grid.len(), 20);
}

#[test]
fn bf_runs_nested_loops() {
    let input = "++++++++[>++++[>++<-]>+<<-]>>.+.\n>++[<+++++>-]<.\n";
    assert_eq!(
        common::run(&common::build("bf"), &["run"; 2], input),
        "HI\n"
    );
}
