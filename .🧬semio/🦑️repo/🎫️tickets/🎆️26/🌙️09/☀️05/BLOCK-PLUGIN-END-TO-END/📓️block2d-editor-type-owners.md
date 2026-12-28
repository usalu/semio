# Block 2D editor type owners

The actual `ae223e214c5f` Wasm build failed on two Block 2D editor externs. The export path used the Semio drawing crate even though the editor's direct dependency is the Block 2D IO writer. The recovery path used the native decode loan crate even though the editor's direct dependency is the framework value facade.

The picture writer now explicitly reexports its existing public `SemioDrawingFormat` type. The editor imports that exact type beside the writer functions that accept it. Its recovery path uses `semio_framework_value::native_decoding::NativeRetirementDecodeControl`, the existing facade for the same control type already used in Block 5D. Both repairs preserve existing behavior and use the exact direct Cargo externs selected for the editor.

The language-neutral fixture `🧪️block2d-editor-dependency-owners.json` and independent TOML/actual Cargo graph verifier rejected the old sealed source in `20261227T130704675Z-16544-7eorb2` and accepted the live source in `20261227T130704647Z-16545-9471lt`. All three edited Rust files parsed with the pinned compiler in `20261227T130940403Z-26346-jcz9hf`. The previous managed build also compiled the 5D editor's use of the same framework value facade. Actual 2D typechecking remains the release gate.
