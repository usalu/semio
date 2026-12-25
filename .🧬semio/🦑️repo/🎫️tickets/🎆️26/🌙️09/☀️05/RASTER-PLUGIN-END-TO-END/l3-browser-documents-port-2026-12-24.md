# Live's document list and Delete, ported to l3 (raster-content, 2026-12-24)

Patch `l3-browser-documents-port.patch` (111 files, `patch -p1`, dry-run clean on l3 when written). By three-way merge (base `HEAD`, l3, live); **not compiled, no test run**.

## What is in it
- `ShellHost/🗃️browser-documents` (list with Delete and its confirmation), `🗂️local-documents` (kept documents, File commands), `🆕️new-document`, the browser folder of the store worker, and every file of live they import.
- Because live's files are taken as they are, their other live changes come along (the closure is relative imports: 63 files taken from live, 34 new, 18 merged).
- `🚑️guest-recovery` arrives unmounted; l3 keeps its own lifecycle recovery. The mount is `guest-recovery-port-on-live.patch`.

## Merge choices
- Toast tones: l3's `bg-popover` (live: `bg-background`). `route-and-chrome`: l3 (superset, storage-full notice). Destructuring and import lists: both.
- `🔀️surface-switch`: live (l3's copy differed from base only in line endings).
- `🧩️module-loader`: **kept l3**. Live's imports `SurfaceRenderRefusedError`, which `🔁️turn-settle` does not export, in live either: live is mid-change there.
- Reproduce: `l3-browser-documents-closure.py` then `…-resolve.py`; the `🎛️command-registry` import lines, `surface-switch` and `module-loader` were fixed by hand.

## Not in it
File-menu "Delete document…", freed bytes, closing in other tabs: they sit on the store port raster-build is writing now.
