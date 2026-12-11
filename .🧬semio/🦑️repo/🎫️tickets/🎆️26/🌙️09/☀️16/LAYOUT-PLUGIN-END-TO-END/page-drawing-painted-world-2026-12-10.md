# Page Drawing Pointer Alignment After Framing

The React and WGPU pointer producers already report the world position that corresponds to each painted sample. Zoom to Page updates viewport framing independently of the saved Layout camera. Recomputing a framed sample with the saved camera displaced Drawing gestures and Layout frame hit tests.

The common Layout resolver validates the finite sample and viewport, consumes a complete finite host world pair when supplied, and applies the saved camera for a caller that supplies only a screen sample. A malformed half-pair leaves selection or hover alone and fails Drawing projection. Drawing applies the page's actual painted affine inverse after checking the exact issued child member. The raw pointer bridge preserves the Drawing modifier flags. Shift extends Layout selection unless the caller supplied an explicit extend value. See [the bridge and hit-test fixtures](page-drawing-world-wire.md).

Active shape previews use the original Drawing operation already qualified by the current render source. This limits preview access to a ready borrow for the exact parent, reference, child and operation identities. Non-shape tools mount no shape preview. See [the preview implementation](page-drawing-preview-implementation.md).

## Verification

- The isolated native Rust run `20261210T195149682Z-89818-umn92w` passed 25 neutral rows and the singular guard. It compiled the extracted production resolver, framework camera transform, Drawing projection and release behavior, tool routing, and Drawing window cancellation. It did not compile the complete Layout app.
- Independent SQLite run `20261210T195224597Z-90499-qkyobg` reproduced all six coordinate resolver fixture expectations.
- Pinned rustfmt runs `20261210T195224598Z-90500-9e2ctl` and `20261210T195345409Z-92069-ucsdeb` parsed the changed input, preview, replay and fixture source. The integrated bridge and command tests still need a native build.
- The [signed browser observer fixture](signed-original-exact-acceptance-2026-12-10.md) passed for a real Chromium dedicated Worker WebSocket. The exact-source signed Layout journey remains outstanding. The existing publication receipt failed comparison at Cargo.toml, and the host reported 3,909,500,928 free bytes.
- The [hosted replay recipient](layout-original-replay-owner-frontier.md) now owns the typed replay output. The signed actor admission and query publication still need integration and execution.

The current-source browser journey must still exercise framing, held preview, one parent history edit, undo and redo, archive reopen, and signed Package byte round-trip. No current-source browser verdict is available.
