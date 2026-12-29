;; Parts 13 and 22. Fails for one input, and the host must survive it.
(module
  (func (export "div") (param i32 i32) (result i32)
    local.get 0
    local.get 1
    i32.div_s))
