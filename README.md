# Learn Wasmtime Internals

A series that reads the source code of [Wasmtime](https://github.com/bytecodealliance/wasmtime) and builds `mini-wasmtime`, a small WebAssembly runtime, in Rust. We start with a function of two instructions and implement each feature when a program needs it.

- Read in English: https://dotcom07.github.io/learn-wasmtime/
- 한국어로 읽기: https://dotcom07.github.io/learn-wasmtime/ko/

## Run the code

The runtime generates ARM64 machine code, so it runs on Macs with Apple silicon only.

```
git clone https://github.com/dotcom07/learn-wasmtime
cd learn-wasmtime
cargo run add.wasm "add 2 3"
```

Part 2 shows how to create `add.wasm`.

## What is in this repository

- `src/`: the runtime
- `programs/`: the WebAssembly programs that each part runs
- `tests/`: tests that run the same programs on the real Wasmtime
- `site/`: the posts
