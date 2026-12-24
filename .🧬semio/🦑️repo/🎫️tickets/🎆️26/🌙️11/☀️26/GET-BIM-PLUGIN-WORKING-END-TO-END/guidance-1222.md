# Guidance (2026-12-22)

Goal: the author always sees the active tool, the next step and its options. `S` = the BIM `✳️any` subset, `E` = `S/✏️editor`, `U` = `🧰️framework/🔨️modules/🖱️ui/🧱️elements`.

No cargo, playground or browser was run. All Rust below is uncompiled and its tests are unrun.

## Changes

| Topic | What | Files |
| --- | --- | --- |
| Status line | "Tool (Key) · next step · keys" per utility, EN and DE, from one table; the entry field's placeholder says what the step takes and is its accessible name | `E/🎛️chrome/🪜️prompts`, `E/🎛️chrome`, `E/🗣️terminology` |
| Keys | `keys_of(utility, stage)`: Tab, Space, Backspace, Esc | `E/🎛️chrome/🪜️prompts` |
| Type in use | second status line: chosen type, else selected library entry, else the first; "none yet, create one in the options" | `E/🎛️chrome/🧰️tool-options` |
| Options rail | measure group tagged with the armed utility: type, location line, height, offset; "Create <type>" when the family is empty | `E/🎛️chrome` |
| Remembered options | `BimConfig.tool_options` (editor-wide, persisted locally), command `setToolOption`; the empty plugin config became `BimConfig` everywhere | `E/🎚️config`, `E/🎮️commands/🧰️set-tool-option`, 105 files of `E` (names only) |
| Config macro | `window_config` record macro split into `bim_config_record!` and `bim_window_config!` | `S/🖌️render/🪟️window-config` |
| Snapping | group of 11 toggles in plan and 3D (`toggleSnap`) | `E/🎛️chrome` |
| Checking | `engagements(.., found: Option<&SeverityCounts>)`; `None` reads "Checking model… N%" (`Facts.checking`), never an old count | `E/🎛️chrome` |
| Rail unfolds | arming a tool with options unfolds the Utilities rail (not on mobile); it can be folded again | `U/🪟️Window`, `ShellHost/📋️panel-hosting/🟠️mode-windows` |
| Step while folded | strip under the top chips while the Actions pane is folded | `U/🪟️Window` |
| Announcements | polite live regions for the tool step and for the check result; progress is shown outside any live region | `U/🪟️Window`, `U/🎮️Engagement` |
| Icons | 26 missing catalog icons drawn for this repo (all plugins), catalog list and README updated, generated catalog rebuilt | `🧰️framework/🔨️modules/🖼️assets` |
| Distinct tool icons | `beam-arc`, `ceiling-scan`, `room` in the utility rows and the space entity row | `E/🪛️utilities`, `E/🧩️entities/🗂️entity-table` |
| Icon test | every utility icon of every plugin is in the catalog (reads the Rust declarations) | `🔣️icons/🧪️tests/🪛️utility-icons` |

## Tests run

- `U/🪟️Window/🧪️tests/🧩️component` and the Engagement tests (vitest, ui-react config): 27 of 27.
- `🔣️icons/🧪️tests/🪛️utility-icons` (bun): 2 of 2.
- `repo typecheck` of the four changed TS files: no result, the memory warden cancelled it (9 GB against a 2 GB grant).

## Audit claims

- Missing icons: confirmed; 26 across all plugins.
- Shortcut badges under a wrong key: not found. The only path is `UtilityDefinition.keys` to the button title; host-input confirms.

## Open

- Rust compile and Rust tests (chrome, prompts, tool-options, config, set-tool-option).
- The icon test is the `test` target of `@semio-tech/assets` (not run through the project graph yet).
- The wgpu renderer has no step strip, live regions or rail unfolding.
- Argument pickers for commands moved to the tools owner.
- Drawing surface role and label: done by host-input.

## Scenario `model-from-scratch`

| File | Content |
| --- | --- |
| `bim-model-from-scratch.ts` | the browser run: 19 steps with real pointer and key input, screenshot and effort per step, report `model-from-scratch.json` |
| `bim-model-from-scratch-plan.ts` | pure parts: options, house, expected counts, calibration, ledger, IFC expectation |
| `bim-model-from-scratch-ifc.py` | IfcOpenShell comparison of the download |
| `bim-model-from-scratch.test.ts` | 6 of 6; runner test 25 of 25 |

The browser run itself has never run (no server, no build), so its selectors are only checked against source. Likely points of failure on the first run:

- the plan is calibrated from the pixels the outer walls change; a camera refit while drawing breaks it (reported as a finding);
- the rail's "Create <type>" control, the action pane's category rows and the schedule cell are located by id or label and may need adjusting;
- the model is read from the properties summary rows, so the Properties panel has to be reachable by the "Inspection" then "Properties" labels;
- `download` waits for one file per export action.

`bim-editor-speed.ts` exports only its probe and statistics; the scenario reuses the probe and copies its window selectors.

## Discoverability pass over the features landed on 2026-12-22 (Rust not compiled, nothing run in a browser)

Fixed:
- `draw-section` and `draw-elevation` had no prompts: three steps each, Space turns the view direction, labels EN/DE, two fixture rows in `chrome/prompts`.
- Editing inside a group now shows "Editing group {name} · Esc: close the group" (announced as the step line with the select tool).
- Refusals `bim.group.*` and `bim.bcf.*` say what to do next; group command descriptions name Ctrl/Cmd.
- Icons drawn: `dimension` (dimension no longer shares offset's), `section-mark` (draw section no longer shares split wall's), and the missing `door-closed`, `group`, `scan-eye` used by entity rows and toggles.
- The utility icon test read a `catalog` key that `shortcodes.json` no longer has; it now derives the ids from the SVG files. 2/2 pass.
- Checked: no key is bound twice (97 bindings), no two utilities share an icon.
- `file-import.size|failed|nothing|arguments`: actionable EN/DE texts in `guidance-1222.patch` (framework Rust table, TS table and fixture together so they stay equal; `git apply --check` passes).

Open:
- The issues panel now has an import row (`bim-issues.import`, added by the tools owner, not compiled).
- Progress and cancel of large files use the Tasks window; its texts and screen reader names were not checked.

## Authoring from an empty model (2026-12-23, not compiled)

- `E/📮️dispatch-context/🌱️starter`: brings site, building, ground floor (level 0, 3 m), its plan view and, when needed, material and type, as mutations in front of the authoring step, in the same edit. Fixture and unit test beside it.
- Used by the drawing gestures (`E/🧵️gestures`, plan and 3D), `createEntity` and `createView`. Component families get no default.
- Buttons: "Start with a ground floor" (plan, 3D, section measures), then "Add storey above" (plan measure, outliner building row). Both dispatch `createEntity` kind `storey`.
- Not possible from BIM: "Load an example" and "Open or import a file" (shell actions; a canvas window body cannot hold buttons) and localized utility group labels (the app labels overlay is always empty and only 20 framework category ids are translated; `UtilityDefinition` has no group label).
