;; Part 26. Opens a file by name, copies it to standard output, and returns the WASI error code.
(module
  (import "wasi_snapshot_preview1" "path_open"
    (func $path_open (param i32 i32 i32 i32 i32 i64 i64 i32 i32) (result i32)))
  (import "wasi_snapshot_preview1" "fd_read"
    (func $fd_read (param i32 i32 i32 i32) (result i32)))
  (import "wasi_snapshot_preview1" "fd_write"
    (func $fd_write (param i32 i32 i32 i32) (result i32)))
  (memory (export "memory") 1)
  ;; 0: file descriptor, 4: byte count, 8: one buffer as (address, length), 1024: its bytes
  (func (export "cat") (param $name i32) (param $len i32) (result i32)
    (local $error i32)
    ;; Descriptor 3 is the first directory the host allowed. 2 asks for the right to read.
    (call $path_open (i32.const 3) (i32.const 0) (local.get $name) (local.get $len)
      (i32.const 0) (i64.const 2) (i64.const 0) (i32.const 0) (i32.const 0))
    local.tee $error
    if
      local.get $error
      return
    end
    (i32.store (i32.const 8) (i32.const 1024))
    loop $more
      (i32.store (i32.const 12) (i32.const 4096))
      (call $fd_read (i32.load (i32.const 0)) (i32.const 8) (i32.const 1) (i32.const 4))
      local.tee $error
      if
        local.get $error
        return
      end
      (i32.store (i32.const 12) (i32.load (i32.const 4)))
      (call $fd_write (i32.const 1) (i32.const 8) (i32.const 1) (i32.const 4))
      local.tee $error
      if
        local.get $error
        return
      end
      (br_if $more (i32.load (i32.const 12)))
    end
    i32.const 0))
