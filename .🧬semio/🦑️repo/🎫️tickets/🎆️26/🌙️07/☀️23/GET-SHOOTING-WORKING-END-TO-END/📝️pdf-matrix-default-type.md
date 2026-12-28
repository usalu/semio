# PDF matrix native default type

The a028 WASI fingerprint reports `native path defaults require a const function returning a bounded primitive or fixed primitive array` at `🌈️colour-and-graphics-state/🦀️.rs:132` (`PdfPattern.matrix`) and `🖼️xobjects/🦀️.rs:162` (`PdfFormXObject.matrix`). Live `NativeReceive` derive `const_default_type` accepts a syntactically explicit primitive array of at most 16 elements, but does not expand the path alias `PdfMatrix`. The alias is `[f64; 6]`; both existing schema entries also declare fixed arrays of six binary64 values.

The two live fields now spell `[f64; 6]` explicitly, preserving the underlying Rust type and unchanged const identity functions. The derive admissibility gate was not relaxed. Frozen a028 was not edited and a new source capture is required.

The new neutral two-case fixture checks field spelling and the existing schema, using SQLite as an independent fixed-length oracle. It failed before the edit. The new and prior const-default tests pass together with 23 assertions. These are source/schema tests; neither actual macro expansion nor Cargo compilation was run in this slice.
