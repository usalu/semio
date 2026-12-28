# f15 terminal Cargo diagnostics

The wf0cTt3 report lists two failed units. A complete scan of p702c0c output fingerprints found only these two failing crate fingerprints (`20261228T140156552Z-14240-1x2tai`):

- `semio-s-artifact-shooting-shooting-inferences`: six substantive errors in the Shooting config binary owner. `default_glb_format` is a String path default rejected by native derive; five E0015 diagnostics name non-const `default_camera_position`, `default_camera_target`, `one_f64`, `default_fov`, and `default_layer_visible`.
- `semio-s-artifact-stdio-gltf-model-snapshot`: three E0277 variants plus one E0308 from the same `GltfAttributeTree` `Array(Vec<Self>)` retirement derive; the glTF owner is being fixed separately.

A multiline attribute scan of 204 live Shooting authored, non-test Rust files found exactly six `#[value(... default = ...)]` paths, all in the config binary source and exactly the six above (`20261228T140214743Z-15075-m8mw74`, `20261228T140229940Z-15634-rih60w`). The scan ran before the coordinator's concurrent fixes and does not prove subsequent compilation. No production source edits or builds were made in this audit.

The independent f15 recursion review found the derive emits `Deferred<#ty>` into its generated enum; explicit `Vec<GltfAttributeTree>` prevents `Self` rebinding, and `#[retire_owned(recursive)]` makes the tree readiness constant and guards cold traversal at 64 nested levels. `Vec` cold quotes also limit drop-owning elements to 16. The flag does not implement `retirement_always_ready`, so a separate `Vec<GltfAttributeTree>::retirement_ready()` can still scan every element. Scoped f15 source-pattern scans across framework, OS and all authored plugin Rust identified no other RetireOwned struct/enum with a `Vec<Self>` field (`20261228T135957428Z-9849-5kzz0f`, `20261228T140108571Z-12710-wdw6vt`); this is not a scan of external Cargo dependencies or proof of compilation.
