# Browser Gap Scenarios, 2026-12-14

Closes the browser side of P4, C8/C9 and M4 from `coverage-gap-recheck-2026-12-14.md`. Generators write the json; the json is never hand-edited.

## Scenarios added

| Scenario | Generator | Json | Steps | Gap |
|---|---|---|---|---|
| `range` | `gen-actions-range.py` | `process-actions-range.json` | 11 | P4 |
| `stock` | `gen-actions-stock.py` | `process-actions-stock.json` | 13 | C8, C9 |
| `hover` | `gen-actions-hover.py` | `process-actions-hover.json` | 9 | M4 |

All three pass `check-scenario-syntax.mjs` (33 steps, 0 problems). Registered in `browser-serial-batch.py` (stage `light`, ports 9569, 9570, 9571), `composite-browser-oracle.py`, `acceptance.sh` (group 3 pairs and the verdict list) and `run-published-process-acceptance.sh`; `test-browser-serial-batch.py` (light stage 15 to 18) and `test-composite-browser-oracle.py` updated and green.

## UI findings (no UI change was needed)

- C8/C9: the editor already exposes stock resize and move. Inspection of the stock lists editable `Width`/`Depth`/`Height` (or `Radius`) and `X`/`Y`/`Z`/`Angle`; commits go through `patchInspector` to `resizeStock` and `moveStock` (`🎮️commands/🔎️inspector/🦀️.rs`, `stock_patch_operation`). Native coverage is `🧪️tests/🔬️unit/🪵️stock-edit`. No source was changed, so no Hub rebuild is required for these scenarios.
- P4: the live out-of-range diagnostic cannot be reached from the browser. Every committed Inspection edit is clamped and snapped (`parameter_constrained`), and no shipped extension machine carries a stored out-of-range value (scan of all catalog and fixture json: only the rule-case fixtures do). So `range` asserts the browser-visible half of the shared fixture `📌️panels/🔍️inspection/🧪️tests/range-diagnostic.json`: each of its six cases is typed in millimetres into the Table Saw Rip Cut Kerf (real bounds 2 to 5 mm from the wood catalog, read at generation time), must be committed clamped to the bounds and step-snapped, and neither the English nor the German diagnostic text may appear. The shared English/German templates are asserted structurally. Showing the diagnostic itself in a browser needs a way to load a document holding an out-of-range machine value; none exists (no machine-json import), so the diagnostic text stays covered natively by `range_diagnostics_match_the_shared_fixture`.

## P4 via document import: built (`range-import`, 16 steps)

- Native writer: `viewer_writes_range_diagnostic_archives_for_the_browser`, appended (env-gated by `SEMIO_PROCESS_COPY_ARCHIVE_FIXTURES_DIR`, inert otherwise) to `viewer/🧪️tests/🔗️integration/🦀️.rs`; run by `range-archives-run.sh` (status 0, 1 passed). It wrote `🗑️generated/range-archives/process-range-0..5.semio-archive`, one per fixture case, each a saw whose Kerf is the case value.
- Domain finding: the viewer loaded all six archives, including 0.5, 2.0 and 0.0 against bounds 0.001 to 0.1, and no `.refused` file was written. Document load therefore does not enforce parameter ranges; only the inspector edit path clamps. Whether the editor's `Import Document…` behaves the same is confirmed only by the browser run.
- Scenario `gen-actions-range-import.py` produces `process-actions-range-import.json`: per case, import the archive, select Generic Saw, open Inspection, check the Kerf input and assert the fixture's English text (for example `✕ Error: Kerf is out of range (needs ≥ 1mm, have 0mm)`) or its absence; then switch to German and assert the German text on the last imported document. If a case ever has a `.refused` file the generator emits a refusal-notice assertion instead. Registered like the others (port 9572; light stage now 19 cases); both python tests pass. Regenerate the archives with `./range-archives-run.sh` (wrap it in `repo capacity run --memory=4096 --cpu=2` if the capacity warden kills bare cargo, status 143) before `gen-actions-range-import.py`.
- Additional changed files: `gen-actions-range-import.py`, `process-actions-range-import.json`, `range-archives-run.sh`, and the shared test file above (additive).

## Scenario content

- `stock`: select the Timber Beam row, read the stock fields; Height x 1.25 (mesh hash and volume change, width, depth, position untouched), Undo, Redo, Undo; X + 0.05 (mesh hash changes, volume and size unchanged), Undo, Redo; non-numeric Height refused; final Undo restores the demo (4 steps, original volume).
- `hover`: arm Generic Saw Cut, 40 pointer moves with zero pause across the workpiece. Bounds (wall clock, loose): ghost settles within 2500 ms of the last move, max frame gap 1500 ms, max long task 1500 ms, at least 75 percent of the moves seen, no committed step. The native twin bounds work units instead; browser time bounds should be tightened after the first green runs.

## Run verdicts

Not run (`range`, `stock`, `hover`, `range-import`): the Hub is not served (`http://127.0.0.1:6022/` returns no response, no listener on the Hub ports) while the Hub build agent works; the `repo` runner layer is also broken. Run with `V=<tag> ./run-chrome-scenarios.sh range stock hover` once the Hub serves. The `stock` selectors (row pointer click on `Timber Beam`, `input[aria-label=...]`, `instancesJson`/`meshesJson` keys `label`/`meshId`/`data`) and the `hover` probes are unverified against a live page and may need one calibration pass.

## Changed files

Created in the ticket folder: `gen-actions-range.py`, `gen-actions-stock.py`, `gen-actions-hover.py`, `process-actions-range.json`, `process-actions-stock.json`, `process-actions-hover.json`, `browser-gap-scenarios-2026-12-14.md`.
Updated: `browser-serial-batch.py`, `composite-browser-oracle.py`, `acceptance.sh`, `run-published-process-acceptance.sh`, `test-browser-serial-batch.py`, `test-composite-browser-oracle.py`.
No editor, schema or UI source changed.
