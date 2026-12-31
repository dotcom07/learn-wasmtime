;; Part 15. An array in linear memory. Nothing stops the caller from asking for too much.
;; Part 16 removes the bounds checks. Parts 17 to 20 make the loop fast.
;; Parts 23 and 24 run it in the interpreter.
(module
  (memory (export "memory") 1)
  (func (export "sum") (param $at i32) (param $len i32) (result i32)
    (local $total i32)
    block $done
      loop $next
        local.get $len
        i32.eqz
        br_if $done
        local.get $total
        local.get $at
        i32.load
        i32.add
        local.set $total
        local.get $at
        i32.const 4
        i32.add
        local.set $at
        local.get $len
        i32.const 1
        i32.sub
        local.set $len
        br $next
      end
    end
    local.get $total)
  (func (export "grow") (param $pages i32) (result i32)
    local.get $pages
    memory.grow))
