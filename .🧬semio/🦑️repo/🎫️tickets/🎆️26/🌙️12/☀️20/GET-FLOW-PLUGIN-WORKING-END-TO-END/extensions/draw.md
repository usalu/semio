# 🖍️ Flow Draw extension

## State (23 Dec 2026)

- 71 operators, each with shared cases and English and German texts (62 at the first report, plus path move, line to, curve to, arc to, fill rule, union all, difference all, intersection all, imported drawing).
- TypeScript oracle: 2 pass, 0 fail (`sh ts-tests.sh ext-draw …/🔬️oracle/🟦️.ts`).
- Rust: run queued, result below.

## Operators (ids without the `draw.` prefix)

| Group | Count | Operators |
| --- | --- | --- |
| Shapes | 13 | shape.rect, ellipse, circle, line, polygon, star, roundedRect, sector, ring, regularPolygon, grid, arrow, dimension |
| Paths | 17 | path.polyline, rect, arc, quadratic, cubic, spline, svg, move, lineTo, curveTo, arcTo, close, reverse, offset, simplify, at, divide |
| Style | 4 | style.fill, stroke, opacity, fillRule |
| Gradient | 2 | gradient.linear, radial |
| Transform | 7 | xform.translate, rotate, scale, skew, mirror, matrix, fit |
| Arrange | 5 | arrange.align, distribute, array.linear, polar, grid |
| Group | 3 | group.merge, named, layers |
| Boolean | 7 | bool.union, difference, intersection, xor, unionAll, differenceAll, intersectionAll |
| Clip | 1 | clip.apply |
| Text | 2 | text, text.size |
| Inspect | 7 | inspect.bounds, area, perimeter, contains, points, count, name |
| Import | 1 | io.scene |
| Export | 2 | export.svg, pdf |

## Jobs with progress and cancellation

Staged (`⏳️staged`): path.offset, all booleans, and now path.simplify, array.linear, array.polar, array.grid, arrange.align, arrange.distribute, inspect.area, io.scene. Every other operator is one announced, cancellable call (`☝️direct`).

## Review fixes of this round

- path.divide walked the outline once per part (quadratic); now one walk.
- inspect.area: crossing outlines (a bowtie measured 0) and overlapping same-wound contours (measured twice) now give the painted area.
- lineTo, curveTo, arcTo, move on a text-only drawing built a path from nothing; they refuse now.
- Outline editing of a group or a drawing with text dropped text and styles silently; a notice says so (`draw.path.look-left-out`).
- Too few points for polygon, polyline, spline: refusal in English and German.
- io.scene: a present but unreadable cap, join, dash, rule, miter, opacity or clip was ignored; it refuses now.
- Arrays keep the group name; export.svg writes it as `<title>`.

## Open list of the first report

| Item | State |
| --- | --- |
| Host never released drawings | Closed by the core: the extension claims and releases handles (`🧪️tests/🎟️claims`). |
| No progress or cancellation | Closed, see above. |
| Group name only in the value | Partly closed: SVG title and arrays. Booleans and further grouping make a new shape without the name. |
| path.offset self-intersections | Closed for closed outlines (region engine). An open line leaves out a part that would turn around and says so, but is not cleaned of other self-intersections. |
| Measurements on flattened outlines, text as its box | Stays: the kernel holds no font metrics. |

## Open

- `packaged_descriptor_carries_the_registry_manifest` fails until the component is described again: `🧩️component/🔣️.json` is of 20 Dec (20 operators). A component build does it (core session).
- `T/ext-harness/draw/Cargo.toml` lacks `semio-s-plugin-flow-draw-text`, so it can no longer build the crate. The run uses `🖍️draw/Cargo.toml`, like brep.
- export.svg and export.pdf are one kernel call each: no progress inside it.

## Files touched in this round (all under `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/`)

`🔀️arrange`, `🛤️paths`, `📐️geometry`, `🧰️values`, `🔷️shapes`, `🔍️inspect`, `📥️import` (all `🦀️.rs`), `🧪️tests/🔬️unit/🦀️.rs`, `🧪️tests/🧫️fixtures/🔣️.json`, `🧪️tests/🧫️fixtures/☝️direct/🔣️.json`, `🧪️tests/🔬️oracle/🟦️.ts`.

In this ticket: this report. `extensions/draw-fixtures.py` is older than the cases file; do not regenerate from it.

## Rust runs (2026-12-24, log `🗑️generated/rust-local/ext-draw.log`)

- Last complete run: 31 tests, 9 passed, 22 failed, all traced cases from dictionaries dropped without retiring (`OrderedMap` ownership rule). Fixed in the extension afterwards; **not yet verified**.
- `packaged_descriptor_carries_the_registry_manifest` stays red until a component build regenerates `🧩️component/🔣️.json` (20 operators there, 71 in code).
- Ticket harness `ext-harness/draw/Cargo.toml` lacks `semio-s-plugin-flow-draw-text`, so tests run with the extension's `Cargo.toml`.
- Newest run stopped outside the extension. Crate `semio-os-infinite-board-dag-host` (lib), 4 errors, file `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🧭️host/🗺️minimap-widget-and-retirement/🦀️.rs`:
  - line 106: `artifact_retire_struct!` for `DagPointerState` does not list the new field `drop_rows`
  - line 108: `artifact_retire_struct!(DagPaintState {..})` does not list the new field `marks`
  - Likely change: add `drop_rows` to the list at line 106 and `marks` to the list at line 108 (owner to confirm; a sync may still be mid-delivery).

- Rerun after the coordinator's `drop_rows`/`marks` fix (06:36–08:04, run `20261224T053653597Z-12044-92tobg`): ended by SIGINT (exit 130) while still compiling dependencies; no compile error, no tests ran. Sender of the signal unknown (not this session).
