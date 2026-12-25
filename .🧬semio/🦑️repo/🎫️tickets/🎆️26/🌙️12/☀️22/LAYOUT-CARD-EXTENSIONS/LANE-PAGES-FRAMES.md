# Pages and frames lane, 24 December 2026

Nothing is compiled. No Rust test has run. `E` = `…/✳️any/✏️editor`.

## Written
1. **Page formats** (`E/🎮️commands/🧵️patch-page/📏️page-format`): the page unit is points (default 595 × 842; STEP export uses 25.4/72). A3/A4/A5 from ISO 216, Letter/Legal/Tabloid and 16:9 (13⅓ × 7½ in) from inches, rounded to whole points, matched within 1 pt. Format and orientation are derived. `patchPage` fields `format` and `orientation` (inspector selects) and palette commands `setPageFormat`, `setPageOrientation`. One emit per change. "Custom" changes nothing and is not offered in the palette.
2. **Draw tools** (`E/🎭️modes/✏️edit/🛠️tools/🖊️draw`): `r`, `shift+t`, `i`. Live rectangle, snapping at both ends, shift square, alt centred, click default size, Escape cancels (again: back to Select). Release selects and returns to Select. A drawn text frame gets its own new story and opens in text editing; `addFrame` still binds the first story. The image tool is always listed and refuses with `LINK_REQUIRED` without a link.
3. **Gumball snapping**: streamed and committed drags snap like Select drags (window `snapping` option); one-shot moves stay exact; the unmoved axis stays still. Guide lines drawn from the staged leaf. No ctrl/meta bypass: the gumball host sends no modifiers.
4. **Find and replace** (`E/🎮️commands/🔎️find-text`, panel `E/📌️panels/🔎️find`): tab "Find and Replace" with query, replacement, match case, whole word, "3 of 12" / "No matches", previous, next, replace, replace all. Commands `findNext` (F3), `findPrevious` (shift+F3), `replaceText`, `replaceAllText`, `setFind`. No chord on mod+g / mod+shift+g (groups lane). Moving between matches does not open the text field: the match is highlighted on the canvas (`CanvasRenderInput.highlight`) and the frame that holds it is selected and framed (`FrameHoldingWork`, run in turns by the retained job; both added by the text lane). Overflow matches stay at the story's first frame and say so. Double click and Enter still edit. Emptying the query field clears the highlight.

## Schema (not the document)
- Window transient: `pointer.kind` gained `draw`.
- App config: new string `find` (JSON of `LayoutFindState`), mutation `set-find`. Rust, `🔣️.json`, `🟦️.ts`, `🛰️.proto`, `🔗️.graphql` under `E/🎚️config`.

## Framework changes (generic, any plugin)
- **App find**: an app declares a keybinding with action `openAppFind` and args `{panelTabId, fieldKey}` (`🛂️manifest/⌨️shortcuts`, Rust and TS; the app builder admits it when the tab exists). The shell reveals the tab and focuses the field. While declared, `ui.find.toggle` moves to `mod+shift+f` unless the user overrode it. Layout declares `mod+f`.
- **Reversible submit**: a `submit` binding with `reversible: true` makes Enter on unchanged text submit and Shift+Enter submit with `reverse: true`; a changed draft commits as before. Inputs without it behave as before. Law in `ui_contract::reversible_submit_key` / `uiReversibleSubmitKey`, fixture `🧫️text-controls`.
- **Escape** leaves such a field: React returns focus to the canvas that last held it (`ShellHost/🔎️app-find`); wgpu drops the field focus, which leaves keys with the active window. The match stays selected.
- Both renderers. wgpu: `shortcut_table_for`, `open_app_find` (reuses the pending line focus), `route_edit_key`.

## Tests
- `semio-s-artifact-layout-layout-editor-commands-4`: `formats_and_orientations_follow_the_shared_fixture`.
- editor-commands companion: `draw_gestures_create_the_box_the_fixture_names`, `gumball_drags_snap_like_select_drags`, existing gesture and gumball tests.
- `semio-s-artifact-layout-layout-editor-commands` (lib): `matches_follow_the_shared_fixture`, `replace_all_keeps_the_style_of_each_match_start`, `next_previous_and_replace_walk_the_placed_stories`.
- panels: `the_status_counts_matches_in_both_languages`; config tests.
- editor: `🧪️cases.rs` roster, keyword and bridge laws; transform-tool tests; `edit_mode_exposes_its_tools_as_app_tools`.

## Third-party checks
- `find-text` `🔮️oracle.ts` (RegExp) and gesture `🔮️oracle.ts` (three `Box2`): passed through a scratch Node shim, not through `repo test-file` (it waited for memory). Mode `tools.json` oracle not run.
- Page formats: no paper-size library is installed, so the fixture cites PWG 5101.1, ISO 216, ASME Y14.1 and ECMA-376, and the Rust test converts those values itself. `pypdf` oracle removed.

## Open
- After a single Replace the holding frame is located on the text before the edit.
- No canonical (NFC/NFD) matching.
- Find frames: `FrameHoldingWork` wiring is untested here; no test drives the retained job through `layout.find.locate`.
- wgpu changes and every Rust test above are uncompiled; no test drives the wgpu `open_app_find` path. `shortcut_conflicts` may now report `mod+f` against the yielding shell row.
- hub `🧩️component/🔣️.json` not regenerated.

## TypeScript runs (framework step)
- `repo test-file` shortcuts `🧪️tests/🟦️.ts`: 4 pass. `ShellHost/🧪️tests/🔎️app-find` (new, added to the react Vitest config): 2 pass.
- Text-control law (no runner of its own): 52 checks passed with plain Node.
- `repo typecheck`: `🔎️app-find` passed. For the other changed renderer files it started generators (`*-rs:generate`, `typegen`); it was stopped because cargo was not allowed here. No generator process was left. Those files are not type-checked.
