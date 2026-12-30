# Preview mounted-route recheck

Two concrete mounted regressions were found against earlier ticket reports:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx:373` renders `LastPictureViewV1` without its required `shellRoot`. Its declared prop is required (`🌐️World3dHost/🖼️last-picture/🟦️.tsx:120–125`), and the replacement effect dereferences `shellRoot.current` (`:195`); this is a type error and a runtime error once a saved picture reaches that effect. The keeper already receives the shell scope at `ShellHost/🟦️.tsx:353–358`; its scoped canvas/window filter remains in place. The missing view prop defeats the mounted handoff documented in `SAVED-PREVIEW-SCOPE-DEC29.md`.
- `🌐️World3dHost/🟦️.tsx:502–551` contains nudge, camera and context-menu handlers but no grid selection cursor/dispatch. The independent helper `🌐️World3dHost/⌨️keyboard/🟦️.ts:20` still exports `gridKeyIndex`, yet a bounded search of the World3dHost production tree found no caller. This differs from `grid-keyboard-react-dec16.md`, which documents Home/End/arrows and Enter/Space dispatch in the mounted host. Current capture handles selected-object arrows as nudges before bubble handling, so grid ownership must be resolved at that boundary. The prior fixture and browser result do not establish current behavior.

Read-only source inspection only; no code, native build or browser was run. Changes by other agents after the sample can alter these findings.

## Mounted repairs

The current World3d host had also lost the reference mapper’s quaternion and locked-pick fields and the texture-status callback and overlay. The Sourcing photo producer and R3F reference layer still owned these contracts. Restored the projection, selection guard and viewport-local notice mount. The scope includes the runtime document, controller, surface, window and Canvas attempt. Six original or added checks failed before the repair. All 11 pass afterward, including the independent Three.js orientation oracle and mounted source-wiring assertions. The reference texture jsdom suite passed 23 tests.

ShellHost now supplies the exact root already used by the saved-preview writer to the saved-preview reader. The mounted call-site regression failed before that restoration and passes afterward. The 17-test jsdom saved-picture suite passed again.

The React Grid cursor now consumes its explicitly authored keys ahead of the nudge and camera lanes. Its live region exposes the item and ordinal, and activation sends the canonical interaction ID, granularity and existing merge mode. A nested control cannot activate the grid and passive selection/presentation disables the grid. The pure neutral fixture passed three tests with 31 assertions, using SQLite for ordering and Ajv for the renderer input schema. The actual host passed the focused Grid and passive-scene jsdom cases. Native Grid authoring and the WGPU path are tracked separately. No fresh native component or Chromium was used for these repairs.

The mounted Grid fixture counted a Canvas rerender when the first focus-only arrow changed the cursor. The cursor now publishes to the accessibility readout alone. The fixture follows the same sequence and checks that every focus-only movement leaves the Canvas render count at its starting value. Both focused mounted cases pass. This measures component renders in jsdom.

The Pages verifier now includes a desktop Grid journey in both locales. It checks the focused surface’s live ordinal, uses Home and Enter and End and Space, and waits for two distinct guest-confirmed selections. Starting on either endpoint still exercises two changes. Staging requires the corresponding evidence in each locale. Three jsdom verifier cases check both directions and refusal of a visual-only selection, and staging rejects absent, repeated or singleton evidence. The Chromium journey has not run on the fresh candidate.
