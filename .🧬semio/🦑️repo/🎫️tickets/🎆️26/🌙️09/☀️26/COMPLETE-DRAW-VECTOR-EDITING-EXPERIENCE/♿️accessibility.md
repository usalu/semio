# ♿️ Draw accessibility

Nothing was compiled, type-checked or run (test hold). The only checks: `node --check` on the journey script, JSON parsing of fixtures and a hand-written script imitating the fault-notice gate (no findings).

## Open or failing

1. All Rust and TypeScript is unbuilt, and other agents edited the same files at the same time. Expect compile errors.
2. The committed hub descriptor of draw does not yet publish the notice codes: a `describe` is owed. The new gate test leaves that one finding class out.
3. `🧭️two-users.ts` needs a hub, two serves and two seeded accounts; its selectors and flow were written from the two-human harness and never run. The playground journeys cannot run either (it cannot serve).
4. `largeDrawing` records frame times but asserts no budget. No numbers exist yet.
5. No keyboard journey for eyedropper, boolean and trace: what Enter must produce there was not established. `shapeRoundedRect`, `shapeRegularPolygon`, `shapeStar`, `shapeArc`, `shapeSpiral`, `shapePolygon`, `selectLasso` and `transformMove` have no shortcut letter; their journeys assume a utility button with the utility's name.
6. `ValueError` sentences only a defect can cause (work grants, query contracts, cache ownership) keep their English text; people see the localized internal notice. Faults built from them go through `drawing_fault`.
7. wgpu: forced colours cover canvas chrome on the layer path, not the paged snapshot path; reduced motion has nothing to change on the draw canvas; no painted label for the focused outline entry.
8. Undo and redo are announced when dispatched, not when applied.
9. Unnamed generated paths read "Path" (recorded in the completeness audit for the artboards rewrite).
10. The wgpu on-canvas text field's accessibility node (agent ac7c4950a34a735d0) is uncompiled.

## Refusal causes after run ten

Merging causes into shared codes lost which limit was hit. Every cause now has its own code again (`drawing.<area>.<cause>`), in Rust and TypeScript; several codes share one notice sentence. Not done: the limit and the needed value are not carried as data (the refusals are static strings). `drawing.operation.unknown` remains as the guides' own code. The originals were recovered from the last commit and session records, not from memory; one misassignment in the schema validation was found by reading and corrected, so compare that file at the first compile.

## Built

| Area | Change |
|---|---|
| Refusals | Every refusal is a code with an EN and DE sentence saying what happened and what to do, in `🧬️schema/📢️fault-notices` (192 rows), declared by editor and viewer. Lower-layer errors pass through `drawing_fault`, which keeps their code. The eraser's text notice moved into the terminology |
| Keyboard drawing | `keyboardCursor` on the canvas meta layer: arrows (Shift larger), Enter places or presses and releases, Space holds, Escape ends. React `📐️Canvas2dHost/🎯️keyboard-cursor`, wgpu `scene-input`, same pointer lane as a mouse |
| Outline | Canvas layers (or, under `editNodes`, path points) as a bounded, localized list: listbox in React, listbox and options with arrow keys in wgpu. Paging is an ephemeral setting and leaves the selection alone |
| Keyboard | Enter under a shape tool places a default shape; Escape at rest clears a top-level selection, so Tab is not held by the canvas |
| Announcements | Selection summary, tool change, undo and redo, on both targets |
| High contrast | Overlay records marked `chrome` and the host's own rings use system colours under forced colours or more contrast (React) |
| Names | An empty stored name means unnamed and is shown as the kind in each viewer's language |
| Context menu | Make and Release Clipping Mask rows, on the existing `editSelection` operations |

## The form for new refusals

`Fault::from("drawing.<area>.<name>")` plus one row `("drawing.<area>.<name>", LocalizedLabel::native("English.", "Deutsch."))` in `🧬️schema/📢️fault-notices/🦀️.rs`; a lower layer's error is raised as `drawing_fault(error)`, never `Fault::from(error.to_string())`. Sent to agents ac7c4950a34a735d0 and aae0e2f3a9f80a185.

## Test files

Paths under `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`:

- `🧪️tests/📢️fault-notices/🟦️.ts` (bun): the repository gate for the whole plugin, both languages, no sentence refusals
- `✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🌳️outline/🧪️tests/🔬️unit/🦀️.rs`: outline rows EN/DE, window, a cursor for every drawing tool
- `✏️editor/📌️panels/🔍️properties/🎬️actions/🧪️tests/🖱️menu/🦀️.rs` and `🟦️.ts`: mask rows
- `✏️editor/🎮️commands/➕️add-layer/🧪️tests/🔬️unit/🦀️.rs`: kind names EN/DE

Paths under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`:

- `📐️Canvas2dHost/🧪️tests/🌳️outline/🟦️.tsx`
- `📐️Canvas2dHost/🧪️tests/🎯️keyboard-cursor/🟦️.ts`
- `📐️Canvas2dHost/🧪️tests/🌓️forced-colors/🟦️.ts`
- `🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d/🦀️.rs` (`the_keyboard_cursor_matches_the_react_law`)

Browser, in `✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser`: `🧭️journeys.mjs` (`keyboardOnly`, `keyboardDrawing`, `keyboard_<tool>` for 19 tools, `largeDrawing` with 1,000 layers) and `🧭️two-users.ts`.
