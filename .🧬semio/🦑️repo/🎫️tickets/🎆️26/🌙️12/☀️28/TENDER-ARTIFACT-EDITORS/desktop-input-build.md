# Desktop input build fixes

The WGPU event router now keeps one table drag state with the movement flag used to invalidate click chains after a drag. Pointer commits use the same slider geometry API as painting, and the router uses the text within the retained document’s surface ID to validate table intents.

The infinite world interaction compares registry IDs by their text for component previews. The world model also declares the engagement pointer cancel action already used by the authority and publisher.

The focused locked Cargo checks passed for `semio-ui-wgpu-events` and `semio-os-infinite-world-interaction` using the pinned native toolchain and the ticket-local Cargo target. All 13 world interaction `testkit` tests passed across the pointer gesture and unit suites. All three WGPU event router unit tests passed.

The companion now uses the layout crate’s test helpers through a direct dev dependency. Its keyboard fixture reads the stop count into the `u32` range used by the retained nodes. The colour test opens the real popup, runs the retained paint sync to mount its hex field, types an uppercase digit, and verifies a single blur commit and the stored recent colour in normalized form.

Table pointer and keyboard picks share an exact check of the presented action address. Pointer picks verify the mounted row and cell against the presented document, and range picks reject gaps in either axis between frozen and scrolling rows or columns. The tree handle fixture uses a generic transfer payload so it exercises the handle policy. The select wheel fixture uses the current scroll-button geometry and checks the clamp against an independent Taffy calculation.

The locked WGPU run passed all 150 tests across the router unit, control, and event companion suites.
