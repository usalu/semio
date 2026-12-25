# ✂️ Crate splits on l1 (2026-12-24)

Patch: `crate-splits-on-l1.patch` (156 files; `git apply --check` passes on a copy of the l1 files). Built in `/private/tmp/l1-split`. Not compiled yet.

## Sizes (limits: 262,144 bytes, 32 files, 4,000 lines)

| Target | bytes before → after | lines before → after |
|---|---|---|
| surface-paint lib | 259,314 → 198,145 | 4,908 → 3,787 |
| surface-paint lib-test | 363,594 → 255,552 | 6,837 → 4,859 (**still over by 859**) |
| window-actions lib | 278,639 → 175,104 | 4,487 → 2,647 |
| window-actions lib-test | 301,966 → 175,206 | 5,080 → 2,694 |
| pixels lib-test | 262,958 → 236,305 | 3,251 → 3,108 |
| retained-tree-tree lib | 247,876 → 213,781 | 4,415 → 3,709 |
| retained-tree-tree lib-test | 264,825 → 217,187 | 4,735 → 3,787 |

All new crates are far below the limits.

## New crates
- `semio-framework-surface-paint-document` (`📄️document-json`): errors, wire records, layer tree, compositor stack conversion, parser.
- `semio-framework-surface-paint-compositing` (`🧩️compositing`): `RetainedComposite`, `layer_pixel_buffer_key`.
- `semio-framework-surface-paint-stroke` (`✍️gesture/🧾️edit`): paint edit types, live tiles, held previews and patches, resends, path compaction.
- `semio-framework-surface-paint-tests` (`🧪️tests/🥣️companion`): 38 tests through the public interface.
- `semio-renderer-wgpu-shell-host-intake`, `-shell-document-policy`, `-shell-folder-restore`, `-shell-settle`.
- `semio-ui-retained-tree-canvas-content`, `-paint-content`.

## Callers
- Paint: outside callers unchanged; `PaintTarget`, `EditParams`, `PaintEditCommand` and `FrameworkSurfacePaintError` are part of `RasterHost`'s interface and are re-exported by paint. Inside paint every module names the new crates.
- Window-actions: the sibling shell crates, their tests and the settle-pump test name the new crates; the `shell` facade re-exports document-policy, host-intake and settle.
- Retained tree: reconcile's record routing, wgpu scene-state, canvas gestures, paint-editor-and-composite and the image-content laws; the two re-exports left the `retained-tree` facade.
- Pixels: the flood region tests are mounted by `semio-framework-pixels-tests`; `page_count` is public.

## To know before compiling
- Lock files: the framework workspace and the raster bridge were updated offline; the tree split edited other locks by hand. Offline updates of the root, `✏️s` and hub workspaces fail in l1 (`rusqlite` not cached; missing `workspace.dependencies` entries), so their locks are left to the first build.
- `window-actions/⚙️settings-and-dock-persistence/🦀️.rs` (about line 318) calls `answer_artifact_request_v1` with the old 4 arguments; l1 and live have it, it is not from the split, and window-actions will not compile until it is fixed.
- Tile copy r6 takes the same patch; it was only checked against l1.

See `notes-raster-host-state-groups-2026-12-24.md` for the remaining paint tests.
