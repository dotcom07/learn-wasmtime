;; Parts 1, 2, and 21. Two numbers, no state, cannot fail.
(module
  (func (export "add") (param i32 i32) (result i32)
    local.get 0
    local.get 1
    i32.add))
