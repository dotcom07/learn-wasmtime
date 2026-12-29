;; Part 7. The count must survive between calls.
;; Part 8 runs two instances with separate counts, and Part 9 frees them.
;; Part 10 loads it again and again. Part 25 needs thousands of instances of it.
(module
  (global $count (mut i32) (i32.const 0))
  (func (export "next") (result i32)
    global.get $count
    i32.const 1
    i32.add
    global.set $count
    global.get $count))
