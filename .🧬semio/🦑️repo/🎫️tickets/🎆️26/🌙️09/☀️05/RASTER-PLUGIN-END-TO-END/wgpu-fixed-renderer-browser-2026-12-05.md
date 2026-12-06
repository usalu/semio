# WGPU Brush, History and Example Verification

The desktop browser ran at 1,440 × 940 for painting and 1,280 × 720 for the fresh example check. The ticket host captured the rebuilt WGPU renderer from cut `561bb46427a6b946c79131f08d6b1b387c741a7e349fb9bb6cb4f418705494bb` using the managed artifact API. The guest came from cut `0f7873ce9f3799c44987688621f73582102bb1a64661cca2a8822d1dfc2eb5aa`, Raster generation `66f3e542f54c619e0c99e381`. The updated renderer’s changed raw and browser file digests are recorded in the recovery report. An independent HTTP check matched the published bytes of both renderer files and eight pinned guest files. The guest receipt points to raw SHA-256 `eff3513c1780a04237dcba46e8df3c32d1f3ece6773b8d5283ca97893f55bed9`; the served core Wasm measured 336,915,364 bytes and SHA-256 `7865a648c12794705575b007e00cdc9e2cb137b42d51317a70f80b59b5cb715d`. The host used live composition, activation and session with the earlier held guest and fonts.

## Painting and history

Demo rendered its emblem in Composite and Navigator. The pointer selected the Backdrop pixel layer, opened Composite Utilities, and clicked Brush. The visible tool highlighted and its accessible checkbox changed to Value 1. Dragging inside Composite rendered a blue nine-point stroke in both views; the shared image changed from `semio-emblem` to `image-78c31b787a11724b`.

A separate nine-point stroke, from (447, 410) to (566, 404) in the Composite canvas, gave both panes `image-ec9b3d7224e98eda`. Without clicking the canvas or panel again, Control+Z restored `semio-emblem` in both panes and visibly removed the stroke. Control+Shift+Z restored `image-ec9b3d7224e98eda` and the same blue stroke in both. Navigator updated after Composite during Redo, and both were observed in the final settled state. No browser console errors were observed. The earlier series of mixed pointer and keyboard history attempts explains the additional one-point history entry and is excluded from the isolated sequence.

## Example selection

A new browser tab mounted a clean Demo. The real Example selector changed both mounted document IDs to `emblem-study`. Composite and Navigator rendered its Emblem pixel layer, with `semio-emblem`, and the selector displayed Emblem Study. The edited first tab retained Demo during its selection attempts. The successful example switch used the fresh session. Both temporary tabs were closed and the viewport override was reset.

The normal source-cut launcher still has separate custody verification. This browser result uses the ticket integration host with independently verified bytes. [Renderer build and witness evidence](wgpu-renderer-stale-compiler-recovery-2026-12-05.md)
