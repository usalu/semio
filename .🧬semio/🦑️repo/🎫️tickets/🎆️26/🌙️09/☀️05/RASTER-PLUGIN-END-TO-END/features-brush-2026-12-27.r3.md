# 🖌️ Brush dynamics r3, 2026-12-27

**Small patch on top of r2. Rust uncompiled, live source not edited, no cargo, no `tsc`, no browser.**

- Patch: `brush-r3.patch` (23 files), SHA-256 `85057639db737e5c935debf37b82608b18c887b5f611980fd6e106c9ef2da321`.
- `python3 integrate.py --eyedropper --with features-brush-2026-12-27.r2.patch@mask-inverse.patch --with brush-r3.patch@features-brush-2026-12-27.r2.patch` applies with 0 parse failures (320 files).
- Command counts: no change to r2's delta (no new command, keybinding or notice). One new `setPaintTool` name, `brushBitmap`.
- One more shared file: `⏳️pending-work-deadlines-and-spawns/🦀️.rs` (wgpu mailbox).

1. **wgpu redraw.** `has_pending_raster_selection_work` also answers true while a wet stroke has unpainted dabs, so frames keep being asked for. Unproven: that a demanded frame re-stages the canvas surface when nothing else changed.
2. **wgpu samples.** Browser events enter the queue as ordered, discrete events, so they are **not** merged again. Capacity is 256, drained 4 a page. r2 did not reserve room for trail samples; the worker now does, and drops the trail instead of faulting when the queue lacks room. Native winit does merge pointer moves, but it never reports a pen (only mouse and touch), so there are no pen samples to lose there.
3. **Tip from a file.** React: the preset strip has a file field; the browser decodes the picture and sends its 32 × 32 ink as `brushBitmap`, with the same box mean as the selection route. It does **not** go through the guest import route: that route's small form holds only one text field (a few KB of file), and its large form only builds layers. wgpu has no file field; there it stays import, select, “Use selection as tip”.
4. **Oracle.** `brush-tip/🧪️tests/🐍️.py` recomputes all 15 kernel fixture cases: every tip including a picture tip, angle, roundness, scatter (seeded by the first point), tilt, pressure, symmetry, stabiliser. 15 of 15 are identical.
5. **Over 524,288 dabs** a stroke is cut into point ranges that paint one after another in one edit, each with its own kept parts. The host preview cuts at the same points. Within one byte of the commit in the TypeScript law (each block is rounded to bytes by the commit). One single segment longer than the capacity is still refused.

Ran (`node`, small): brush-tip 9/9, live stroke 21/21, preset strip 2/2, the Python oracle. Parse checks pass on all changed files. The new paths in the retained stroke work are untested.

Compile first: `semio-framework-pixels`, `semio-framework-surface-paint`, raster mutations, editor commands, the wgpu renderer crates.
