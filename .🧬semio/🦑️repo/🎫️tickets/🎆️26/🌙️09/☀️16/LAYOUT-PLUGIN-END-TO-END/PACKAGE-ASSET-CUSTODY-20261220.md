# Package asset custody

The editor imports one original image at a time into retained paged bytes. The coordinator and export engine available on authenticated peers m02, m06, m11, m13, m15, m16, m21 and m22 predate the caller. Their coordinator SHA-256 is 3596dcd4bc75dff06ff87c4d3f40e408e255c377a27fce0e9af007f3fd33aec2. No newer authenticated implementation was found.

The asset source now copies at most one borrowed page per turn, with no flattening. The provider quotes the actual paged radix depth and the scan and replay check it against retained Work before page borrowing. Coordinator queries expose only the current link and scan phase; table lookup quotes do not touch retained table contents. The export owner adds the lookup quote for manifest and central-directory turns and pays the same bounded link-plus-entry size in OutputWork before using the retained table. The existing provider still revalidates the original publication and retains its exact source until coordinator retirement.

Added paged source and coordinator phase/lookup regression assertions. Rustfmt parsed all eight changed Rust files. Strict Repo source limits passed for both export-sources and engine-export; engine test closure is at 3324/4000 active lines. No heavy Cargo build or Rust test was started, so type checking and runtime execution remain to be verified by the managed Layout build.
