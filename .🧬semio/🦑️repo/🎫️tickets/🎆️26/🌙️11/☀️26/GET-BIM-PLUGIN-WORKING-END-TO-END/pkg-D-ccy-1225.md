# 🖊️ Package D (row 7, detailing), 25 December 2026

Written in `~/.frz/ccy-pD` only. **Nothing was compiled or run**, apart from the Python oracle (passes) and `rustfmt --check` for parse errors (none). Schema unchanged.

Paths below are relative to `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## What the user gets

| Capability | How |
| --- | --- |
| Arc segments (detail line, filled region) | Space (or alt+m) switches straight/arc; an arc is its end, then a point it passes through; also the option `Segments` |
| Region holes | Alt+T, or the option `Drawing makes`; the ring goes into the selected region, else the one under its first corner; one `set-detail` |
| Grips | Select one detail item: drag corners (all rings) and insulation/break ends; drag a segment middle to bend it; ctrl/meta/alt drag on a middle adds a corner; ctrl/meta/alt click on a corner removes it (a three-corner hole goes as a whole) |
| Grips by keyboard | Tab / shift+3 choose a grip, a typed point moves it (bends through it for a middle), Backspace removes a chosen corner, Escape lets go |
| Region colour | Now set as the region fill, which canvas, SVG, PDF, DXF and raster already paint |
| Item line style | Item `line_style` enters the element pen; a view element or filter override still wins |
| Options rail | Pattern list and "no pattern", insulation width, zigzag size, segments, hole target; `setToolOption` and the pick lists take them; EN and DE |

## Also fixed

- The drafting tool read the option keys `pattern`, `width`, `size`, which never matched the stored `tool.option` keys.
- DXF would have written group code 62 twice for a region with both a fill colour and a coloured pen.

The detail-component tool read `family` without its tool prefix and had no way to set it. It now reads `detail-component.family`, which `setToolOption`, the pick lists and the options rail set (detail families only); tested in the drafted tests, with a new `options` field on the editor test `Rig` (`🧪️tests/🧰️fixture/🏗️model/🦀️.rs`).

## Files

- `✏️editor/🧵️gestures/📐️plane/🦀️.rs` (ring helpers), `📏️annotate/🖊️drafted/🦀️.rs`, `🎯️select/🦀️.rs`, new `🎯️select/🖊️detail-grips/🦀️.rs`
- `✏️editor/🎛️chrome/🦀️.rs`, `🎮️commands/🧰️set-tool-option/🦀️.rs` and its fixture, `📋️manifest/🗂️picks/🎛️choices/🦀️.rs`, `🗣️terminology/⚠️fault-and-utility-labels/🦀️.rs`, `🧩️entities/🖊️drafting/🦀️.rs` (`set_shape`)
- `🧬️schema/💡️inferences/🖊️detailing/🦀️.rs`, `🗺️plan-linework/🖊️drafting/🦀️.rs`, `🖌️graphics/🦀️.rs`, `🚪️io/📤️export/📄️sheets/🖋️dxf/🦀️.rs`
- `Cargo.toml` of `📮️dispatch-context` and `🎮️commands/🧱️core`: new dependency on the hatch crate ; the two edges are added to the model workspace and `🌎️hub` `Cargo.lock` (`lock-strict-1224.py`: nothing missing or undeclared in all four workspaces)
- Tests: `📏️annotate/🖊️drafted/🧪️tests/` (`🔬️unit/🦀️.rs`, `🧫️fixtures/🔣️.json`, `🧫️fixtures/🐍️.py`), mounted in `🧵️gestures/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`

## Open

- Not compiled: the Rust tests have never run; expect small type errors.
- No test asserts the colour or line style in the SVG, PDF or DXF output.
- `🧪️tests/🎛️choices/🦀️.rs` called `stored` without the language argument; fixed with `None`.
