;; Part 3. The same code must be able to run with two separate counts.
;; Part 4 loads it again and again. Part 10 needs thousands of instances of it.
(module
  (global $count (mut i32) (i32.const 0))
  (func (export "next") (result i32)
    global.get $count
    i32.const 1
    i32.add
    global.set $count
    global.get $count))
