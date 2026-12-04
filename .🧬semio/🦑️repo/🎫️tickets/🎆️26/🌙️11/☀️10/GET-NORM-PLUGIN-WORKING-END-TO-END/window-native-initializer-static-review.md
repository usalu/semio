# Window Native Initializer Static Review

The field inventories appear to cover the native effect, Job admission, and Window load owner. The Window allocation stays inside `MaybeUninit` until final input placement, and cancellation frees the erased allocation without dropping a partially initialized owner. Absent-field byte copies use `MaybeUninit<u8>` and require full coverage before typed access.

Compile check: `📥️retained/📦️typed-pack-load/🛬️native/🦀️.rs` line 171 uses unqualified `size_of_val` but its explicit imports include only `size_of`, `ManuallyDrop`, and `MaybeUninit`; confirm the configured prelude or qualify the function. Large fields initialized through whole-field macros still require a demand within the mounted ceiling; the exact build and runtime tests must verify those bounds.

Static inspection only; no build or runtime test was run.
