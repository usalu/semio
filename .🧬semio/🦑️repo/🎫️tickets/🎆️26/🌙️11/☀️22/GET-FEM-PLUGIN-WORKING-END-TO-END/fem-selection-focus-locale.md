# FEM Selection, Focus and Locale Triage (C4c, C9)

Agent `selfocus`. Source: `fem-matrix-1037-triage.md`, results `🗑️generated/matrix-v3-1037/{2d,3d}/`. Reproduction runs under `🗑️generated/selfocus/`.

## Verdicts per row

| Row | Verdict | Evidence |
|---|---|---|
| `2d.focus.entity` | **Product defect, fixed** | Fresh 2D boot: select node from the Artifact tree, press Inspection Focus -> no camera change in 8 s (`changed ms -1`, probe `matrix-v3/sf-focus-probe.mjs`, `p5`). Same probe after one click on the Model pane title -> camera moves (`p6`, 4883 ms). `focus-entity` addresses `window_id`, else `focused_window_id`; a session nobody touched has no focused pane (the shell seeds a window KIND id, not an instance id), so it faulted `window-required` / `window-stale` and Focus did nothing. |
| `2d.act.clearSelection` | Cascade (harness state) | Isolated fresh run PASS (`r2`). In the matrix the selected row was a SECTION (`chs76`), i.e. `selectRow` hit a stale tree after C1/C2/C3 left the editor in a bad state. |
| `2d.act.selectAll` | Cascade | Isolated PASS, 9/9 selected (`r2`). Matrix run had 11 elements and the Summary still shown after the verb: state left by earlier failed history/delete rows. |
| `2d.act.setSelectionMode` | Cascade | Isolated PASS (`m2`): Single -> Shift+click keeps 1, Multiple grows. |
| `3d.act.selectAll` | Harness readback (+ cascade) | `elements=undefined`: `x.counts()` returned null (summary not reachable in the polluted session; same `counts null` as `3d.io.import-archive`). Selection itself was correct (16 SELECTED). Isolated PASS, elements=16 (`s3`). |
| `3d.act.setSelectionMode` | Cascade | `picks true/false` is the correct Single behaviour (second pick did not grow); isolated PASS (`s3`). |
| `3d.shell.command-locale` | Harness stale (already fixed upstream) | Current `lib.mjs` `commandRow` (category tabs plus `revealCommandList`, edited 18:59-19:11) finds `command.os.os.setLocale`, expands it and `...arg.locale.input` renders 160x27 px. PASS alone (`l1`) and inside the whole `shell` area (`l2`). The 10:37 run predates that harness rewrite and the Command panel redesign. No product change needed. |

No harness edit was needed; the declared surfaces (palette verbs via `commandRow`) are what the checks already use. The 2D selection rows should be re-measured after C1/C2/C3 land; they are not independent defects.

## Fix (product)

`focus-entity` (2D and 3D) now resolves the addressed window as: explicit `window_id` (stale id still refused), else the focused pane if it is a live instance, else the first Model window instance, else `window-required`.

Changed files (under `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/`):
- `◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🎯️focus-entity/🦀️.rs` (new `addressed_window`)
- `◻️2d/.../🎯️focus-entity/🧪️tests/🔬️unit/🦀️.rs` (new law `focus_entity_without_a_touched_pane_frames_the_model_window`)
- `🧊️3d/.../🎯️focus-entity/🦀️.rs` (same `addressed_window`)
- `🧊️3d/.../🎯️focus-entity/🧪️tests/🔬️unit/🦀️.rs` (old `none -> is_err` assertion replaced by law `focus_entity_without_a_touched_pane_frames_the_model_window_3d`)

Harness added: `matrix-v3/sf-focus-probe.mjs` (focus probe, optional pane-touch argument).

## Laws

See result lines appended below.
- 2D: `cargo test -p semio-s-artifact-fem-2d-editor --lib -- focus_entity` -> 5 passed, 0 failed (includes the new law).
- 3D: `cargo test -p semio-s-artifact-fem-3d-editor --test editor_app -- focus_entity` -> 3 passed, 0 failed (includes the new law; the first run failed only because the new test's view lacked a Model instance, fixed in the test).
- Disk was full once (os error 112); freed 60 GB by deleting the stale `C:\t\re`.

Browser re-verification of `2d.focus.entity` needs the republished wasm (not yet done).

READY FOR WASM
