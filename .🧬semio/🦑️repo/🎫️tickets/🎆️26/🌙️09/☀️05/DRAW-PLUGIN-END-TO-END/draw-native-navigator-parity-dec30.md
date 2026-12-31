# Native navigator parity

The navigator and rotation Rust modules existed but were not registered by the canvas camera crate. The navigator referenced removed rotation functions and a removed camera field, while its unit test expected an obsolete fixture schema. The camera crate now registers both modules; this does not change the browser Draw host, which uses the TypeScript navigator.

Native layout, drag and key calculations now follow the current TypeScript formulas. Arrow movement is in screen axes after rotation, Shift moves half a viewport, and Home with no content returns no camera. The native test reads the existing language-neutral navigator fixture for layout, drags and keys, checks all four existing rotation angles, and checks empty Home and unsupported keys. Existing rotation tests also become registered.

The existing TypeScript/D3 navigator test passed 2/2 (`20261230T194826190Z-98302-e9zmnn`). The affected camera files passed repo limits with no near or over rows. Native fixture and rotation tests were submitted as `20261230T194819310Z-91346-5pxkns`; compilation and execution remain pending. A direct exact-source rustc probe was submitted before the implementation, but it waited for a 3,584 MB admission and was cancelled; there is no native red or green result. No fixture schema was changed.

The three changed Rust files also passed the tree-sitter syntax check (run `20261230T194926428Z-67890-cscxr9`); this is not Rust typechecking.
