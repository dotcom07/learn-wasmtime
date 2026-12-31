;; Part 13. The function to call is chosen while running, and one lives in the host.
(module
  (type $unary (func (param i32) (result i32)))
  (import "host" "triple" (func $triple (type $unary)))
  (table funcref (elem $double $triple $zero))
  (func $double (type $unary)
    local.get 0
    i32.const 2
    i32.mul)
  (func $zero (result i32)
    i32.const 0)
  (func (export "apply") (param $slot i32) (param $x i32) (result i32)
    local.get $x
    local.get $slot
    call_indirect (type $unary)))
