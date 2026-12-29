;; Part 16. Objects that point to each other. After `clear`, nobody can reach them.
(module
  (type $node (struct (field $value i32) (field $next (ref null $node))))
  (global $head (mut (ref null $node)) (ref.null $node))
  (func (export "push") (param $value i32)
    (global.set $head (struct.new $node (local.get $value) (global.get $head))))
  (func (export "clear")
    (global.set $head (ref.null $node)))
  (func (export "sum") (result i32)
    (local $at (ref null $node))
    (local $total i32)
    (local.set $at (global.get $head))
    block $done
      loop $next
        (br_if $done (ref.is_null (local.get $at)))
        (local.set $total
          (i32.add (local.get $total) (struct.get $node $value (local.get $at))))
        (local.set $at (struct.get $node $next (local.get $at)))
        br $next
      end
    end
    local.get $total))
