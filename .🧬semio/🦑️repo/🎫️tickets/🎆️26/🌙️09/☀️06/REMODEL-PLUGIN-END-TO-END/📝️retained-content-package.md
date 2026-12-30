# Retained tree content package investigation

The reported live path `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🖼️content/📦️packages/🦀️rust/Cargo.toml` remains absent; the whole `🖼️content` directory is absent. The exact manifest is also absent from both `/Users/ueli/.l/3f08/c/bdc1dbcff86d` and `/Users/ueli/.rb/o/34f9/c/96f2f8b5bdf3`.

Tracked Cargo manifest search found one direct dependency: `🍃️nodes/📦️packages/🦀️rust/Cargo.toml:28` depends on `semio-ui-retained-tree-content` via the missing relative path. The live `🍃️nodes/🦀️.rs:10` reexports that crate’s `canvas_content` and `paint_content`. Live and bdc retained trees contain `🍃️nodes/🧊️canvas-content/🦀️.rs` and `🍃️nodes/🎨️paint-content/🦀️.rs`, providing the local content implementations; the older 96f snapshot lacks these modules. These facts identify the ownership seam but do not establish the missing manifest or all its dependencies. No source was changed and no build was run.
