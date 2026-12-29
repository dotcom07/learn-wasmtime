;; Part 4. The greatest common divisor of two positive numbers.
;; It repeats until the numbers are equal, and subtracts the smaller from the larger.
(module
  (func (export "gcd") (param $a i32) (param $b i32) (result i32)
    block $done
      loop $next
        local.get $a
        local.get $b
        i32.eq
        br_if $done
        local.get $a
        local.get $b
        i32.gt_u
        if
          local.get $a
          local.get $b
          i32.sub
          local.set $a
        else
          local.get $b
          local.get $a
          i32.sub
          local.set $b
        end
        br $next
      end
    end
    local.get $a))
