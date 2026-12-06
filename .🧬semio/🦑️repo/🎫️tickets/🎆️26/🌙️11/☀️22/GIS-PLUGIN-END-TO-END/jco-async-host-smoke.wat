(component
  (type $f (func (param "x" s32) (result s32)))
  (import "probe" (func $host (type $f)))
  (core func $lower (canon lower (func $host)))
  (core module $m
    (import "" "probe" (func $host (param i32) (result i32)))
    (func (export "answer") (param i32) (result i32) local.get 0 call $host))
  (core instance $h (export "probe" (func $lower)))
  (core instance $i (instantiate $m (with "" (instance $h))))
  (func $answer (type $f) (canon lift (core func $i "answer")))
  (export "answer" (func $answer))
)
