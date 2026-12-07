# Native Paint Suite

The observed scene and mask failures assumed that a single scene build finished the retained compositor. The compositor performs bounded work and can remain pending across turns; isolated-layer and mask views invalidate the previous view. The tests now select the desired view and advance until the job reports completion before reading the scene or image. The shared mask oracle still checks the exact alpha and origin, and the existing adjustment test compares its result with the external `image` implementation. No production compositing behavior was changed.

The keyboard fixture expected ArrowRight to leave a 100-pixel layer at its center. Both the Rust host and React start at zero-based `[50,50]` and apply the arrow, so the correct announcement is column 52 and the stamp center is `[51.5,50.5]`. The language-neutral fixture now records those results.

Two MCP native suite requests timed out at the five-minute RPC boundary. A direct `repo cargo --tool=semio --store=shared --configuration=prototype --parallelism=1 -- test -p semio-framework-surface-paint --lib` remains live. It could not acquire the source-snapshot lock and fell back to the live tree. The source files immediately after the edits had SHA-256: test `4b0e1aec2d35e3b1d040bbdfa614d17003e125c3d4ded52e10ca9e292e5cff6f`, keyboard fixture `729af94a612af0c5609af520770ee2fb4fd400753d06ef2a347d3cab3821201e`, raster host `32316958ceca009c1f057b7f17b1dfb05dd7cffdeb2d02390fee90b3776458df`, compositor `ccc6c29968d4637a47eb792e64bfd51ebf48fe59578fd558c67a4f5d3e75608e`, keyboard `7a55719a52e874cec34d6a8af6a01e8f987254b78b985c1ecf37207358ff3921`.

The direct run subsequently reached the cargo capacity gate and is waiting for host memory; it has not started compiling.
