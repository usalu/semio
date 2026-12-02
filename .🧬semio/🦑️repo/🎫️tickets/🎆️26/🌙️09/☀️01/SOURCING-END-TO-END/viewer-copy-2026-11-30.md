# Viewer Copy Regression 2026-11-30

## Root cause
Both suspected defects were checked; only (2) is real.

1. Selection does reach the copy command. The failing step (`journey-surfaces.ts`, "viewer Copy is offered and mod+c on a viewer row ...") only FOCUSES a row (`locator.focus()`), it never selects one, so the viewer's `rows` selection is legitimately empty. Copy of an empty selection is a refusal by design (`viewer_copy_emit`, unit law `viewer_copy_writes_the_selection_refuses_an_empty_one_and_never_mutates`). Not a selection regression; the step is not weakened.
2. The refusal was undeclared. `📋️clipboard/🦀️.rs` raised `Fault::from("clipboard.copy.empty-selection")`: `Fault::from(&str)` yields code `app.message` with the text as MESSAGE, and notices resolve by fault CODE (Rust `fault_notice`, TS `faultNotice`). No code-from-message promotion exists, so the shell logged `undeclared refusal app.message: clipboard.copy.empty-selection` (a journey fault). Sourcing declares no `fault_notices`; FEM's per-app rows keyed on that string never matched either (dead). Build 12 vs 13: the typed dispatch/operation changes now surface the settled refusal to the shell notice path.

## Fix
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📋️clipboard/🦀️.rs`: copy/cut/viewer-copy refuse an empty selection with a real code `clipboard.copy.empty-selection`, empty paste with `clipboard.paste.empty` (helpers `copy_refusal`, `paste_empty_refusal`).
- Framework-owned EN/DE notices (one table for every editor and viewer): Rust `FRAMEWORK_FAULT_NOTICE_LABELS` (105 -> 107) in `🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs`, TS twin `🏷️notice-labels/🟦️.ts`, fixture `🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json`, schema `🧬️schema/🔣️framework-notices/🔣️.json` (code pattern now admits `clipboard`, and `interaction`/`file-import`, whose existing rows the pattern already missed).
- Result: the refusal is a localized notice (EN "Nothing is selected to copy or cut. Select something first." / DE equivalent), no console error, no fault.

## Tests
- Rust: `🎠️kernel/🧪️tests/🧪️framework-notices/🦀️.rs` new law (both codes, both locales); sourcing viewer unit law now asserts the code.
- TS: `🧪️tests/🧪️framework-notices/🟦️.ts` same law over the shared fixture.

## Wasm
Rebuild NEEDED (sourcing viewer/editor guests carry the new fault code). TS-only parts (tables) are served from source.

## Duplicate clipboard rows removed (coordinator request)
- Removed the `clipboard.copy.empty-selection` and `clipboard.paste.empty` rows from the authored sources `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/.../✏️editor/🖥️play-app/🦀️.rs` (FEM 3D) and `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/.../✏️editor/🎛️play-app-editor/🦀️.rs` (FEM 2D).
- Searched `✏️s`, `🌎️hub` and `🧰️framework` for any other literal `clipboard.*` notice row: no other app keeps one; only the framework table, its fixture/tests and the raising code remain.
- Derived artefacts NOT regenerated: `🌎️hub/🧩️compositions/🏗️fem/🧩️component/🔣️.json` (4 stale rows) and the binary `🛂️.descriptor.semio` are emitted by the describe/component build of the FEM wasm (`🔌️plugin/🖨️describe/🛂️descriptor-emission`); no standalone repo command exists, and hand-editing the length-prefixed binary is unsafe. They refresh with the coordinator's FEM component rebuild (the FEM component must be in that rebuild, not only sourcing). Until then the stale rows are harmless (framework table resolves first).

## Open items
- FEM component rebuild to refresh the composition json and descriptor.

## Verification status (honest)
- NOT yet run (still queued after >25 min, behind other agents' grants, 3 more jobs ahead): the kernel cargo test (`framework_notices`, log `🗑️generated/viewer-copy-kernel.log`) is still queued in the capacity warden behind other agents' grants (waited >10 min). It continues in the background; read the log for `test result`.
- NOT yet run: sourcing viewer unit law, vitest `framework-notices`, and the journey step en+de (needs the wasm rebuild plus the all-journeys run to finish; only 4 of 6 summary lines existed).
- Expected journey outcome after the wasm rebuild: the step passes en+de because the refusal now has a declared framework notice instead of an `undeclared refusal` console error.
