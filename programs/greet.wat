;; Part 27. Takes a string and returns a string, but Wasm functions pass only numbers.
(module
  (memory (export "memory") 1)
  (global $top (mut i32) (i32.const 1024))
  (data (i32.const 0) "Hello, ")
  (func $alloc (export "alloc") (param $len i32) (result i32)
    global.get $top
    (global.set $top (i32.add (global.get $top) (local.get $len))))
  (func (export "greet") (param $name i32) (param $len i32) (result i32 i32)
    (local $out i32)
    (local.set $out (call $alloc (i32.add (local.get $len) (i32.const 7))))
    (memory.copy (local.get $out) (i32.const 0) (i32.const 7))
    (memory.copy (i32.add (local.get $out) (i32.const 7)) (local.get $name) (local.get $len))
    local.get $out
    (i32.add (local.get $len) (i32.const 7))))
