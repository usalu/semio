# Surface paint split (2026-12-24, agent a1a6, for the draw ticket)

`semio-framework-surface-paint` was over the 4000 active-line wasm budget, so every react playground refused. Two new crates below it:

- `semio-framework-surface-paint-document` (`🎨️paint/🗂️document`): mounts `📄️document-json`, `🧩️compositing`, `⚠️errors-and-pixels`.
- `semio-framework-surface-paint-stroke` (`🎨️paint/🖊️stroke`): mounts `✍️gesture/{🖌️live-stroke,📌️held-previews,📮️resend,🪢️compaction}`; `PaintTarget`, `EditParams`, `PaintEditCommand`, `RETOUCH_PATH_BYTES` and `gradient_color` moved into its root file.

Module files stay where they are; `pub(super)`/`pub(crate)` became `pub` where the crate boundary needs it. Public names of `surface-paint` are unchanged. Please keep new code in these modules in mind: they are now separate crates.

`✍️gesture/👣️retouch-preview` was NOT moved: it needs `RasterHost` and stays in `surface-paint`.

Measured after the split: `surface-paint` 3,805 of 4,000 active lines (browser cfg, `🌐️wasm-session` included). The next split is listed in `📓️surface-paint-next-split.md` here. New code in `surface-paint` will soon refuse the build again.
