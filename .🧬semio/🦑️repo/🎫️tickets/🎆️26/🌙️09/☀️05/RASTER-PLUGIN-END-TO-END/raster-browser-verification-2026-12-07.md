# 🧭️ Raster Browser Verification 2026-12-07

Launch: `repo run @semio-tech/framework-os-dev:dev-raster-react-prototype --exclude-dependencies` (attempt 9) served at `http://127.0.0.1:56545` after rebuild-then-activate (1070 units, 1 component staged, 0 failures, 2347 s).

## Fixes needed to get there

| Failure | Fix |
|---|---|
| Six-hour native build deadline twice | rustc-wrapper idle waits removed (`rustc-wrapper-idle-2026-12-07.md`), competing test builds held while the launcher links |
| `E0624` private `bounded_first_step_tool_proofs` in viewer | `pub fn proofs()` in `👁️viewer/🧭️navigation/jobs.rs`, called from `👁️viewer/🦀️.rs` |
| `E0308` `&ScopedWindowView` vs `&ViewModel` | explicit match on the scoped view in `jobs.rs::reduce` |
| `plugin-assembly.cancellation-proof` for `setCamera` (describe trap) | `RasterViewCommand` `OpBinary::TOOL_JOB_IDS = navigation::jobs::IDS`; test `viewer_registration_accepts_every_navigation_cancellation_proof` |
| `No space left on device` in the compiler image | deleted 14 stale component runs (8.1 GB) |

## Observed

| Check | Result |
|---|---|
| Boot, Composite + Navigator render Demo | ✅ no console errors |
| Example switch Demo → Emblem Study | ✅ renders in both windows, no console errors |
| Tool strip (Brush, Eraser, …) | ❌ clipped by the 24 px bottom bar and covered by the canvas: `bottom-bar-popover-clipping-2026-12-07.md` |
| Escape / outside click closes Actions menu and Tool strip | ❌ stays open (same report) |
| Brush, undo, redo, switch after edit | pending the tool strip fix |
