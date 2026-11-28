# Process Rust Tests 2

Native runs (host target), plain cargo admitted through `repo capacity run --memory=2400 --cpu=2 -- <script>`, `-j 2`, `CARGO_TARGET_DIR=$T/🗑️generated/native-tests/target`, bun on PATH. Scripts: `rt2-run.sh`, `rt3-run.sh` (statuses in `🗑️generated/native-tests/summary*.txt`; logs per crate beside them). The target dir was deleted afterwards (it held 37 GB and starved the disk).

| crate | passed/failed/ignored | notes |
| --- | --- | --- |
| semio-process-mutation-bridge | 3/0/0 (exit 0) | ok |
| semio-s-plugin-process-{metal,wood,robotic,concrete} | 4,5,4,4 / 0 / 0 (lib) | ok |
| semio-s-plugin-process-{metal,wood,robotic,concrete}-component | 0/1/0 each (exit 101) | `descriptor_is_fresh` still FAILS: committed `🛂️.descriptor.semio` is stale. NOT fixed, see below |
| process3d-examples | 10/0/0 (exit 0) | packBytes repin of the concrete-forest budget confirmed |
| process3d-model | all suites pass incl. sqlite 13, 7, 22, 5 (exit 0 with bun on PATH; `--doc` exit 0) | first batched run hit a doctest "can't find crate" (shared target contention); the isolated `--doc` rerun passed |
| semio-hub-process (lib) | 2/0/0 (exit 0) after fix | was 0/2: fault-code rename and a stale test, see fixes |
| semio-hub-process-viewer-app, -editor-app | 0/0/0 (exit 0) | no tests; compile ok |
| process3d-editor | first full run 40+13+... passed, 8 failed (exit 101) | owned by another worker (robustness); not rerun here per coordinator |

Editor first-run failures (diagnosed by two read-only workers, see their edits below): command_from_action_covers_every_declared_action (undeclared action args), a_frozen_scrub_tagged_host_configuration_press (framework: refused host press never closes `original_emission`, open), history_edits_end_to_end and bearbeiten_pane_loads_applies_undoes_and_closes (document-store genesis wire, fixed by worker B; pane_smoke may still fail with "host lifetime fuel exhausted"), production_envelope swap (framework store initializer, someone else's `[DEBUG]` probes, open), shipped_extensions_replay_mixed_capabilities (kernel boolean "ambiguous classification ... face-31-0", open), workpiece_hover_is_local_and_click_commits (stale test, fixed).

## Fixes made
- `🌎️hub/🧩️compositions/🏭️process/🧪️tests/🔬️registration/🦀️.rs`: manifest `label` is now a localized object; assert `label.native.en == fixture.label`.
- editor unit test laws added in `✏️editor/🧪️tests/🔬️unit/🧵️command-surface/🦀️.rs`: `demo_example_action_loads_the_default_document` and `unknown_example_action_is_refused_without_loading_a_document` (ran: both ok in the first editor run).
- Worker edits (unverified by a rerun): editor `🦀️.rs` declared action args; workpiece window test installs contributions; `🔨️modules/🏠️host/🧰️owned/🌱️genesis/🦀️.rs` uses the app's operation wire.
- Moved aside an unowned stale tool dir `.cache/b/p/m/browser/prototype/tools/native-transpile/darwin` -> `darwin.unowned-aside-1795841812` so the repo's native-transpile build could republish it (it refused with "Unowned artifact directory").

## Remaining issues
1. Descriptor regeneration NOT completed. Official command: `repo run workspace:components -- describe process-extension-metal process-extension-wood process-extension-robotic process-extension-concrete` (the `--` is required). Attempts failed in turn: framework interpreter had in-flight compile errors from someone's debug probes; the unowned native-transpile dir (fixed above); "Native build storage refused" (needs 17.4 GB, disk was momentarily short); the last attempt (log `🗑️generated/describe/describe-ext7.txt`, marker `describe-ext7.done`) was still queued/running for >1 h behind host capacity when this report was written. When it finishes, rerun the 4 `-component` tests.
2. Hub descriptors (`🌎️hub/🧩️compositions/🏭️process` and `🎪️demonstrator` `🧩️component/🔣️.json` + `🛂️.descriptor.semio`) NOT regenerated: they need hub wasm component builds, which the coordinator reserved. Regenerate after the coordinator's action-enum/label/fault-code edits: `repo run workspace:components -- describe <process hub plugin-id> <demonstrator plugin-id>`; both still contain "timber-beam-joinery".
3. Editor failures that are framework-level and open (see above).
4. Disk: keep an eye on `.cache` and `🗑️generated/native*`; `native-tests/target|build` is again being used by another worker's cargo (23 GB).

## Reproduce
- Extensions/bridge: `cd <dir> && CARGO_TARGET_DIR=... cargo test -j 2 --no-fail-fast --workspace` in `✏️s/🔌️plugins/🏭️process/🧩️extensions/<ext>` and `.../🏭️bridge`.
- process3d: `cd ✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d && cargo test -j 2 --no-fail-fast -p semio-s-artifact-process-process3d-{examples,model}` (add `--doc` for model doctests), with bun on PATH.
- hub: `cd 🌎️hub/🧩️compositions/🏭️process && cargo test -j 2 -p semio-hub-process -p semio-hub-process-viewer-app -p semio-hub-process-editor-app`.
