;; Parts 12 and 23. `triple` is not in this file. The host provides it.
(module
  (import "host" "triple" (func $triple (param i32) (result i32)))
  (func (export "call_triple") (param $x i32) (result i32)
    local.get $x
    call $triple
    i32.const 1
    i32.add))
