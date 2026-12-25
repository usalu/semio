# ⌨️ BIM keyboard cursor, part (b) of `keyboard-cursor-1223.md`

Built in `~/.frz/features1223` only. **Nothing was compiled or run in Rust or TypeScript.** `B` as in the design.

## Built
- `B/🧵️gestures/⌨️cursor/🦀️.rs` (new): `probe` (element under the pointer by the select pick, snap name, measured value, targets within 24 px ordered by distance then id, each with a point the pick confirms), `announcement`, `record`.
- `meta:keyboard` record (`keyboard_cursor_record` in `B/🧰️kit/🦀️.rs`): `utility`, `gesture`, `gestureCycle`, `keyboardCursor {mode, finish, step.minimum 0.001 / 0.1 mm sheet, space/escape "app", targets, announcement}`; `drag` for select on a sheet. Appended to the overlay records of plan, section and sheet in `B/🖥️play-app`; not on 3D.
- `Preview.probe` (`B/🖍️marks`), kept by `ToolSession::preview`; the transient counts it as a preview change and drops it with ghosts; its JSON, GraphQL, proto and TS schemas have it.
- `near` on the plan and section picks; `under` and `near` on `ToolContext` (sheet viewports included).
- Words: the element name as the outliner's, snap, value (decimal comma in German), `empty` / `leer`. The "at most one per 700 ms" rule is the host's.
- Removed: `mod+arrow` / `mod+enter` bindings, `🎮️commands/🧭️cursor-keys`, the nine commands with manifest, args-bridge and label rows, `run_cursor` / `nudge` / `place`, and their tests, including the `cursor` cases of the `gestures-bim-1` conformance case (feature, Python, Rust, fixture).
- Fixture `B/🧵️gestures/🧪️tests/🧫️fixtures/⌨️keyboard-cursor/🔣️.json`; test `B/🧵️gestures/⌨️cursor/🧪️tests/🔬️unit/🦀️.rs` (English and German, own lattice sum, plus the empty words), mounted in the gestures test crate.

## Checked (`python3 -I`)
- Step 0.1 m at zoom 100. The key lists give the fixture's columns: wall 0 → 4, door at 2, pick at 2.5.
- Default door `door-09` is 0.9 m wide: the edge is at 2.45, so 5 arrows is the first count outside the door, 0.05 m from it (pick reach 0.08 m).
- The edited Python conformance file byte-compiles; the edited JSON files parse.
- Crate sizes (bytes / 262144): editor 241090, dispatch-context 216562, gestures 171782, plan 37833, section 35357, kit core 23326.

## Deviations
- New openings are named by their kind (`Door 1`, `Window 1`, `Opening 1` for a void). Before, all were `Opening N`, so the design's announced "Door" / "Tür" could not happen.
- `probe.snap` holds the localized snap name, not the `SnapKind`.
- Targets are computed from the pointer rounded to the 8 px pick reach, so they do not change on every pixel.
- Fixture calls after Tab are `[phase, "target", n, extend]`, because the pixel comes from the published list.
- The fixture model is the testkit `model()` (two storeys, no elements), not one storey.

## Open
- Compile and run the BIM crates and tests. Risk points: door targets rest on the door's plan linework carrying the opening id; select hover now writes the window transient, which may affect the edit-cost or latency laws.
- A section window rebuilds its pages when the announcement or targets change on hover (the overlay is part of its scene key).
- Host side (other session): the live `Canvas2dHost` does not yet read `step`, `space`, `escape`, `targets` or `announcement`.
- Screen reader behaviour is untested.
