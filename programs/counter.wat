;; Part 8. The count must survive between calls.
;; Part 9 runs two instances with separate counts, and Part 10 frees them.
;; Part 11 loads it again and again. Part 26 needs thousands of instances of it.
(module
  (global $count (mut i32) (i32.const 0))
  (func (export "next") (result i32)
    global.get $count
    i32.const 1
    i32.add
    global.set $count
    global.get $count))
