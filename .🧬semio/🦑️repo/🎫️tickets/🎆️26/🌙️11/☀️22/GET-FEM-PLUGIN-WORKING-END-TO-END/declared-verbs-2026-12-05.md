# FEM `declared_verbs` Law, 2026-12-05

Round 2 item 2 of `edit-command-stall-2026-12-05.md`. The law (`every_declared_fem2d_verb_acts_or_refuses_by_name`, `every_declared_fem3d_verb_acts_or_refuses_by_name`, test `declared_verbs::*` in the `editor_app` exe) is the framework's `assert_declared_verbs_honour_their_declarations` (`🧰️framework/.../🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws/🔎️declared-verb-probing`, verdict policy in `🧪️testing/⚖️declared-verb-verdicts`) over each editor, booted on the demo example with the invocations of `🧪️tests/🧫️fixtures/⚖️declared-verb-examples/🔣️.json`.

Result: both laws pass (2D 493 s, 3D 425 s, debug, lanes `C:\t\fn4` and `C:\t\fn5`).

## Findings, verdicts, fixes

Baseline 2D: 20 findings. The 3D law showed the same families plus `az`, `sy`, `sz` of the transforms and `iz`, `j` of `addSection`. Verdict column: **bug** = real verb defect fixed in source; **law** = the law or its example fixture was wrong or blind; **both**.

| Finding (2D unless noted) | Verdict | Cause | Fix |
| --- | --- | --- | --- |
| `setCamera` does not bridge with staged defaults (`fem2d.camera.invalid`; 3D `fem3d.camera.orbit-required`) | bug | `setCamera` was declared with no arguments, yet its command reads a `camera` record: no agent or staged form could ever call it, and the staged defaults decoded to zoom 0. | Declare the `camera` record argument (2D `x`, `y`, `zoom`; 3D `position`, `target`, `zoom`, `up`) required with the window's default camera as declared default. Manifests: 2D `🚀️ui-helpers-and-app-assembly/🦀️.rs`, 3D `📋️manifest/🦀️.rs`. |
| `translateSelection`, `rotateSelection`, `scaleSelection`: every probe settled silently; `dx`, `dy`, `angle`, `sx`, `sy` ignored (3D also `az`, `sy`, `sz`) | bug and law | (1) The verbs act on `ids` or the human's live selection, but `ids` was not a declared argument, so an agent (no selection) could only ever hit the empty target set, which settled silently. (2) The verb accepted a transform that named nothing. (3) The examples named no nodes. (3D: the first example nodes were collinear on x, so `sy`/`sz` moved nothing, and the rotation axis (0,0,k) is the same direction for every k.) | Declare `ids` (`ActionArgDef::entity_ids`, node granularity, "empty transforms the selection") on all three verbs in 2D and 3D. A one-shot transform that resolves to no node or region now refuses by name `fem.gumball.empty-selection` (`empty_selection_fault` in the 2D `🎮️commands/🧭️gumball/🦀️.rs`, reused by 3D, EN/DE notice added to the shared `fem_fault_notices`). Examples now name four non-coplanar nodes (3D) or two nodes (2D) and a generic axis. Unit assertion added to `the_unmounted_route_commits_one_relative_leaf_and_refuses_a_stream`. |
| `focusEntity`: `id` ignored | law (fixture) | The example id `r1`/`sol1` is a raw document id, but the verb takes the interaction address (`scope:1:6:region2:r1`), so the staged invocation was refused exactly like the perturbed ones. | Fixtures use the interaction addresses; the argument now says so in its description. |
| `setResultDisplay` `mode`, `modeIndex`; `setResultAnimation` `phase`, `speed`, `loopMode`, `waveform` (2D and 3D): identical outcome | law | These are pure view-state verbs: they write the results window's persisted config (lane `windowConfig`, no document, no app config) and the fresh fixture has no solved result to paint, so nothing the law fingerprinted (document pack, app config pack, lane names, rendered body, effects, events) differed. The handlers do write the window config. | The law now fingerprints the persisted state of every window instance (`declared_verb_window_configs`, via `PluginApp::window_config_packs`) as part of the outcome. This is the principled expression of "a view-state verb may leave the document identical, but not its window": it stays out of `config_changed` and `touches_document`, so the document-write law (a) is unchanged and no other plugin's verdict changes except that window-only verbs are now distinguishable. |
| `addSection` `name`, `area`, `iy` (3D also `iz`, `j`) | law (fixture) | All arguments required without default and no example, so every probe built a zero-area section that the section guard rejects (commits nothing) identically. | `addSection` example in both fixtures. |
| `patchElement` `value` | bug | The values `materialId`, `sectionId`, `start`, `end` were not checked: a dangling reference reached the diff guard, which rejects silently, so every unknown value looked the same and the user got no named refusal. | `patchElement` (2D) refuses an unknown node, material or section by name (`fem2d.reference.node-unknown`, `material-unknown`, `section-unknown`, same codes and `id` param as `addBar`). 3D `patchElement` edits `roll` in its example and already refuses by field. |

## Law improvements (shared, in the framework)

- `assert_declared_verbs_honour_their_declarations` now appends `observed outcomes of the flagged verbs` to its failure message (staged outcome and both outcomes per perturbed argument, refusal code and detail or lanes, document/config flags and fingerprint). Before, the 20 findings could not be diagnosed without a second tool.
- Window-instance state in the outcome fingerprint (see above).

## Files changed

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws/🔎️declared-verb-probing/🦀️.rs`
- 2D (`✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/`): `🦀️.rs` (import), `🚀️ui-helpers-and-app-assembly/🦀️.rs` (setCamera, `ids`, focusEntity description), `🎮️commands/🧭️gumball/🦀️.rs`, `🎮️commands/🩹️patch-element/🦀️.rs`, `🧪️tests/🧫️fixtures/⚖️declared-verb-examples/🔣️.json`, `🎮️commands/🧭️gumball/🧪️tests/🔬️unit/🦀️.rs`
- 3D (`.../🧊️3d/.../✏️editor/`): `🦀️.rs` (import), `📋️manifest/🦀️.rs`, `🎮️commands/🧭️gumball/🦀️.rs`, `🧪️tests/🧫️fixtures/⚖️declared-verb-examples/🔣️.json`
- Ticket helper `dv-build.sh` (build helper for lanes `fn4`/`fn5`).

Not touched: `🎛️play-app-editor/🦀️.rs`, `🖥️play-app/🦀️.rs`, gumball preview retirement.

## Re-verification, 2026-12-06

Goal: confirm the fixes above still hold on the current shared worktree (peers changed framework and 3D results files in between), without weakening the law.

No new finding and no source change were needed. Both laws were rebuilt from the current tree and run natively (lane `C:\t\fn5`, debug, `-j 5`, helper `run-verbs-1206.sh`; one transient rustc crash `0xffffffff` in `semio-s-fem-static` on the first 3D attempt, retried clean):

- `declared_verbs::every_declared_fem2d_verb_acts_or_refuses_by_name`: ok, 757.60 s.
- `declared_verbs::every_declared_fem3d_verb_acts_or_refuses_by_name`: ok, 871.21 s.

Verbs the browser matrix relies on (`setResultAnimation` loopMode/waveform/phase/speed, `setResultDisplay` mode/modeIndex, `translate/rotate/scaleSelection` with `ids`, `setCamera`, `patchElement`, `addSection`, `focusEntity`) are covered by the fixes and the window-config fingerprint recorded above.
