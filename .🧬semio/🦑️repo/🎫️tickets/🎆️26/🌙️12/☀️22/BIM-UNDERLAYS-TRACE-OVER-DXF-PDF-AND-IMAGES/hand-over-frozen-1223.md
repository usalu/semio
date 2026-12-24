# Underlays for the sealed build (1223e)

Patches and order: `T/1223e/order.md`. Nothing in Rust is compiled or tested. What the feature covers: `hand-over-1223.md`; where the two differ, this file is right.

## Limits in this build
- One import is one edit and one undo. It records at most 245,760 bytes (240 KiB): `IMPORT_LIMIT` in `🚪️io/📥️import/🖇️underlay/🦀️.rs`, the smaller of two framework constants less 16 KiB. The narrowest stage is the port and the replay (262,144), not the 496 KiB of the hub log. That is a DXF of about 2 to 5 MB. In live the same line gives the larger value; then the 6 MiB for a file and a model decide.
- A larger drawing is refused with its own prepared size, the limit and the advice to hide layers or export a cut-out.
- Pictures are reduced to fit: a scanned A1 plan ends at about 1,650 by 1,170 pixels, small text is hardly readable; the notice says so and advises a vector PDF or DXF.
- Saving: a saved document holds the model it began with and the whole history. The guard allows an import only while the document stays below 7 MiB: a document above 8 MiB is saved in this state but does not open again. The rest is reserved for later edits. From 75 % there is a warning.
- Deleting an underlay does not make the document smaller. Only an IFC export that is opened again drops the history, and the underlays with it.

## Try it
Files: `make-test-dxf.py <folder>` writes them; they lie in `🗑️generated/dxf`. New documents start empty: add a storey first.
1. `features.dxf` and `cp1252.dxf`: texts with umlauts, spline, ellipse, dimension, a red dashed layer; nothing of the frozen layer or the layout.
2. `just-below-the-limit.dxf` (1.8 MB) imports; one undo removes it, one redo brings it back, reload keeps it.
3. `just-above-the-limit.dxf` (2.0 MB) and `30-MB-refused.dxf`: refused, the notice names both sizes.
4. Hub document: go offline, import twice and draw a few walls, reload, go online: everything arrives.
5. Import again and again: from 75 % a warning, then a refusal; the document still saves and opens.
6. Draw a wall along a line: it snaps to ends and lines, not to texts. `alt+k` calibrates, `alt+v` moves.

## Known and not solved
- The desktop and wasm sync actors in Rust: an undo that arrives while a refused edit is being taken back can still be queued and refused. The browser worker is fixed.
- Offline, the outbox holds 1 MiB, about four full imports. The next edit is taken back with a notice.
- "Export Document" can still write archives above 8 MiB that do not open again in this state. In live the archive may be 80 MiB but a command into a guest was still 8 MiB when last read: its owner should check that.
- How long measuring a document near 8 MiB takes is not known.
- The IFC and hub sides were only read, never run.

## Update 2026-12-23, 11:30
Patches 2 and 3 are rebased onto the sealed state with the presence change; see the end of `T/1223e/order.md`.
