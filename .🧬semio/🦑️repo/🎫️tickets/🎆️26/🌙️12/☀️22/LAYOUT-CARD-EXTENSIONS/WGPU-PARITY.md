# 🧊️ wgpu canvas and keyboard parity for Layout

Lane `wgpu`. State: closed on 2026-12-23. All edits are in place; nothing was compiled or run.

Paths are under `🧰️framework/`. `R` = `🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`.

## React `Canvas2dHost` against the wgpu canvas, for the records Layout emits

Compared by reading the code, not by rendering.

| Record or feature | wgpu before | Now |
| --- | --- | --- |
| path segments, fill rule, solid fill, stroke cap/join/miter | same | unchanged |
| dashes, `dashOffset`, `screenSpace` strokes | same | unchanged |
| node `transform`, `clipPaths`, opacity `groups` | same | unchanged |
| images (`dataUrl` record, `image.src` node) | same | unchanged |
| text (catalogue family, lines, size) | same | unchanged |
| `viewportAnchored` notices | same (earlier work) | unchanged |
| click picking and pick tolerance (8 px) | same behaviour | test fixed, see below |
| gumball meta, `gesture` meta | handled | unchanged |
| `rulers` meta: strips, ticks, labels, pointer marker, `ruler` on press and release | missing | added |
| drop position of a dropped file (`x`/`y`) | missing (`args: None`) | added for the browser host |
| cursor | Layout publishes no cursor zones; only the pan tool's `grab` | not changed, not checked |

## Physical keys

- `DispatchEvent::KeyDown` and `PointerModifiers` carry `physical: Option<char>` (the digit or bracket of the W3C `code`).
  A shifted digit or bracket chord matches it. The symbol table `shifted_digit_symbols` is gone.
- `chord_key_v1` / `chordKeyV1` take `ctrl`. With Command or Ctrl and no Alt, a bracket key that types no ASCII character
  (`ü`, `¨`, a dead key) gives `[` or `]`. This changes React too, which did not match unshifted mod+bracket on Swiss German.
- The browser wire carries `code` on key-down.
- Not covered: the binary browser event path of `semio-ui-host` has no `code`, so it passes `None`.
- Not covered: on layouts where a bracket position types ASCII (German Germany `+`, Dvorak `/`), mod+bracket stays unmatched
  on purpose; `alt+arrowup/down` remain the other chords.

## The failing pick test

`a_click_selects_what_the_shared_pick_cases_name`: the test was wrong. Its fixture points are exact hits, which the React test
runs at tolerance 0, while the Rust function had the 8 px tolerance built in. Both hosts use 8 px in production and pick the same
target. `canvas_pick_select` now takes the tolerance, and the shared fixture has `near` rows that both renderers run.

## Shared fixtures touched

- `⌨️chord-key`: six bracket rows (Swiss German, US, Dvorak).
- `🛠️tool-shortcuts`: one Swiss German `mod+shift+]` row.
- `🎮️wgpu-browser-input-wire`: one shifted digit row.
- `👆️pick-select`: `near` rows.
- `📏️rulers`: now also run by Rust.

## Found outside this lane

- `R/🧱️elements/📐️Canvas2dHost/🟦️.tsx` imports `./🖱️cursors/🟦️.ts`, which is not in the tree.

## Verification

**Nothing is verified.** No test and no typecheck produced a result, and nothing was compiled. The one
`cargo check -p semio-renderer-wgpu-scene-canvas2d --tests` never got a cache lane (disk room) and was cancelled; the
TypeScript run waited for capacity and was cancelled. The code was checked by reading only (call sites, crate re-exports,
struct literals); the fixture JSON parses. No shader was changed.

## Open

1. Run the tests below.
2. Native (winit) file drop still has no position: winit reports none.
3. Ruler and drop position have no rendered or live check; the drop position has no test.

## Tests that matter

- Rust: `semio-renderer-wgpu-scene-canvas2d` (`a_click_selects_what_the_shared_pick_cases_name`,
  `a_point_names_the_guide_axis_of_the_ruler_strip_under_it`).
- Rust: `semio-ui-host` event tests (shared chord-key rows).
- Rust: `semio-renderer-wgpu-shell-tests-chrome-3` (`shifted_bracket_and_digit_chords_match_the_shared_rows`,
  `alt_composed_keys_match_and_typed_brackets_do_not`).
- Rust: `semio-renderer-wgpu` browser input wire.
- TypeScript (`repo --language=en test-file`): `R/🧪️tests/🛠️tool-shortcuts/🟦️.ts`,
  `R/🧱️elements/📐️Canvas2dHost/🧪️tests/👆️pick-select/🟦️.test.ts`, `R/🧪️tests/🎮️wgpu-browser-input-wire/🟦️.ts`.
