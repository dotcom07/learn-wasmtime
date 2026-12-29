;; Part 2. The result of one instruction feeds the next, so values need a place to wait.
(module
  (func (export "mul_add") (param i32 i32 i32) (result i32)
    local.get 0
    local.get 1
    i32.mul
    local.get 2
    i32.add))
