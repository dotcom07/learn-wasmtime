;; Part 24. Waits for the host in the middle of a loop.
(module
  (import "host" "tick" (func $tick (param i32)))
  (func (export "run") (param $n i32)
    loop $next
      local.get $n
      call $tick
      local.get $n
      i32.const 1
      i32.sub
      local.tee $n
      br_if $next
    end))
