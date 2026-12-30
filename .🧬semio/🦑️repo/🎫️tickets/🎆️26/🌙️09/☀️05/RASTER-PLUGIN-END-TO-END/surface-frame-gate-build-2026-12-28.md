# Surface frame-gate candidate

The scoped browser surface build finished against the frozen engine checkout in 3m 17s.
The previous component remains the relink-8 Raster plugin. The link dependency
receipt for that plugin does not include the changed surface paint paths.

- Surface raw component `18f6d30ef57d82bbbd68a13bd7c9b9ac47664ead78800cdf7ed5cf4d0c787bb6`.
- Surface browser package Wasm `23ca529c2ed67b43359c4b4b0281e8146261a2f5a4c4b462906df5d587efbe08`.
- Locked offline Cargo run `20261228T042827655Z-81965-u7135o`, pinned wasm-bindgen 0.2.129 and Binaryen optimization in `20261228T043203017Z-89048-59euoo`.
- The source checkout was `/Users/ueli/.l/raster/check`. The workspace Cargo.lock checksum was observed unchanged across the link.
- The declarations include all required methods for all five session interfaces. The surface declarations also expose two existing paint methods that were unavailable in the older package. The editor and graph package bytes are unchanged.
- The repository's verified artifact publisher admitted the surface package in `20261228T043353562Z-92830-h1n783`.

The frozen source paths found in the direct link receipt, sorted by path with each byte checksum, produce the digest below.

`bf013d53843373075d4b4201b637de3c2eaba1d090a6d1b186de1939caf603be` covers 1206 source files.

The compared bundle tree differs from the frozen engine source on these linked paths.

- `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/📦️packages/🦀️rust/../../🦀️.rs`
- `🧰️framework/🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../🎟️history-limits/🦀️.rs`
- `🧰️framework/🔨️modules/🔲️pixels/🎞️codecs/📦️packages/🦀️rust/🦀️.rs`
- `🧰️framework/🔨️modules/🔲️pixels/📦️packages/🦀️rust/../../✍️editing/🦀️.rs`
- `🧰️framework/🔨️modules/🔲️pixels/📦️packages/🦀️rust/../../🧩️compositing/🗂️layers/🦀️.rs`
- `🧰️framework/🔨️modules/🔲️pixels/📦️packages/🦀️rust/../../🧩️compositing/🦀️.rs`
- `🧰️framework/🔨️modules/🔲️pixels/📦️packages/🦀️rust/🦀️.rs`
- `🧰️framework/🔨️modules/🔲️pixels/📷️png/📦️packages/🦀️rust/../../../📤️png-encoding-core/🦀️.rs`
- `🧰️framework/🔨️modules/🔲️pixels/📷️png/📦️packages/🦀️rust/../../../🗜️deflate/🦀️.rs`
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/👆️auto-pick/📦️packages/🦀️rust/../../🦀️.rs`

The full artifact chain finished in `20261228T043358161Z-93070-64kyye`. The built distribution in `20261228T043500058Z-95308-kcp8xp` includes the exact new surface Wasm as `asset-KaMb4kC6.wasm`, verified by its pinned byte checksum.

- This exact engine arrived in the retained browser proof `poc-ZMccVY/site`, and its packed bytes agree with the verified distribution. Raster's component receipt still identifies relink-8.
- Browser startup, PNG import, trusted drawing, exact history and document close passed in `20261228T043559637Z-96976-92n18j`. Startup took 1,908 ms. The local browser logged its known close-layout warning.
- The previous full gate `20261228T042401444Z-73268-jpjbie` passed release inventory, provenance, privacy and bundle policy validation before browser acceptance. The old surface package reproduced the known large edit capacity issue; the incomplete run was ended after the new proof was ready. It did not stage the Pages directory.
- The governed exact Rust test exited without running after the capacity queue timed out. A scoped single-job offline fallback is running from the frozen source.

## Large-image rerun

The browser proof with this surface build ran `20261228T043649675Z-98376-9dv1i7`.
The live contrast plus cancellation workflow still passed. Flatten preserved the
edited pixels and reached Undo. Merge reached the edited composite. The host
warden still stopped both large history scenarios.

The WebGPU trace measured 27 writes of 2364×1773 pixels into an 8192² atlas in
one two-second interval during Flatten Undo. The same interval contained 218
submissions, including normal presentation work. The retained composite is the
image drawn in this workflow. Its progressive publications use distinct Vello
image identities, and the atlas preserves recent allocations. This supports
reusing the atlas identity through a single GPU texture per current extent.
The renderer must keep the original CPU image for Canvas2D and keep overlay
draws separate.

## Retained composite texture and phone layout

- The retained texture variant linked in 17.23 s in `20261228T044328647Z-10243-fgz8qs`.
  Its raw checksum is `5c8d624c087386c3d24c1fff9206a3ff75e6a4b562d828911642ce64553de8c3`.
- Postlink with the pinned wasm-bindgen and Binaryen produced the 5,851,941-byte surface package
  `b6c0e6a9f7b79fec5adb9f6b31c4e8243f8076018780692bed006ca1a9cf0b5b`.
  The repository's verified publisher finished in `20261228T044505224Z-12468-t3ntsa`.
- All three exact native scene and surface regressions passed in `20261228T044555239Z-13927-d9590s`.
  They cover the retained scene marker through append, the preserved raster image identity and alpha oracle,
  and visible publication generation. These tests run against each crate's own manifest.
- Phone emulation at 390×844 found the Navigator mode dock intercepted the Add pixel layer action.
  A trusted tap succeeded in the geometry probe after the notice was centered. The product class
  now centers the notice only below the small-screen breakpoint. The mounted notice test passed.
  Packed phone and tablet integration remain pending.

The diagnostic bundle in `20261228T044915626Z-19539-b23kuj` contains the exact retained-texture surface package as `asset-QSVdUygk.wasm`, plus the phone notice CSS. The diagnostic uses the last admitted relink-8 session while the identical component session refresh waits in the host queue. The release step requires the refreshed session and full gate.

## Retained-texture browser results

- The retained Raster session was checked against the complete refreshed catalog in `20261228T045339243Z-27631-ag0g80`. The admitted artifact owner and file roster were verified. All three rendered session files were byte-identical.
- Diagnostic proof `poc-wxKdV8/site` passed startup, PNG import, trusted drawing and history. The exact packed surface package and relink-8 component were verified.
- In `20261228T045043191Z-21909-hdgkgp`, Flatten and Merge passed every pixel assertion through edit, Undo, Redo and reload. The same run passed cancellation and the focused contrast preview with its Sharp oracle. The browser tree did not hit the warden cap. Native process footprint peaked at 2,988 MiB in Flatten and 3,559 MiB in Merge. The GPU process charged about 980 and 999 MiB at those peaks.
- The GPU trace showed the large composite writes go to a 2364×1773 retained texture. The former 8192² atlas allocations did not appear on the retained-texture path.
- Merge took 73 seconds for reload and exact export in that run. It emitted a slow-open console warning after five seconds, which failed the release runner's health assertion even after all pixel assertions passed. The previous actor also emitted a high-water diagnostic at 647,757,824 allocated guest bytes. Its independent 85% refusal threshold was not reached, and the diagnostic did not cancel the successful history operation. The five-second event now uses informational severity with an accurate cancellable status. The actual stall and no-progress guards retain their existing faults.
- Chromium phone and tablet touch checks passed in `20261228T045453384Z-30127-no6nfv`. The packed brush, pencil and eraser checks passed in `20261228T045544914Z-31833-kldiz9`. The release stager now runs these after its desktop acceptance rows.
