ready to land: /Users/ueli/semio-wave-sp/1204/SC5/s1 (SC5s1, 12 files, after SC3s3) and /s2 (SC5s2, 16 files, after SC4s1,SC5s1); queued, precheck prints OK for both

# SC5 (wave 13): every target has a model, 0 targets are refused up front

## 1. Finding (census of the 4,153 authored targets, before = SC4)
The 254 "open writers" were three different facts that SC4 folded into one refusal:
- **166 `mutates-workspace`** (103 of them `generator`-named). The generator contracts (`🔣️taxonomy.json` `generatorContracts`, 39 contracts, 3 with producer bindings) already give exact outputs at inference (`generatorOutputOwners`, `project-assembly` line 388, before the cache policy runs): 39 authored targets are claimed, 12 of the 166 were among them, so after inference they are `declared`. The census could not see that because `repo graph` fails here. The other 154 have no contract and no way to name outputs: 91 fixture generators (`🏭️generator*`, scripts write fixture folders chosen per script, no uniform rule), formatters, appliers (`schema-parsers-apply`), lock sync (`lock`, `members-write`, `workspaces-write`), cleaners, regenerators. Evidence: all are `repo:script` with a mutating verb, none can be bounded by outputs without reading each script.
- **75 `serves-until-stopped`**: servers and watchers. They never finish inside a run, serve what their developer edits, and read the live tree, so a cut is the wrong source for them.
- **13 without a decision** (12 `cache:false` without `metadata.semio.cache`, 1 `unclassified`): not a write model problem, a missing fact. Classified by reading each script.

## 2. The model (typed, schema first)
`✍️writes` schema (closed): `none | declared | observed | resident | open`.
- `observed` (`side-effecting/mutates-workspace` without declared outputs): the task runs on the cut like every task; its write set is what the end of the run finds changed there (created, rewritten, removed; machine state and own writes excluded). `snapshotRunV1` `conclude` publishes exactly that set through the SC1s2 compare-and-swap (`selected` closure + every written path + every removed path guarded against the cut), then removes the removed files from the live tree; a peer edit of any of them refuses the whole publication with the typed `drift.*` rows, nothing is written. Notice `observed.published` (en, de).
- `resident` (`continuous/serves-until-stopped`): admitted without closure, output or refusal (a server with an unbounded input is not refused); `snapshotExecutionGraphV1(graph, source, bound, resident)` binds it to the live checkout instead of the cut: execution strings name live paths, `SEMIO_WORKSPACE_ROOT`/`REPO_ROOT` are the live root, the snapshot markers are empty and the snapshot mode is `off` (nothing it starts takes or joins a cut).
- `open` remains only for what has no class (`no-cache-classification`, `undeclared`) and still refuses before the first task starts, text updated (en, de). The census has none.
- A task that is not `observed` and writes anyway still fails the run typed (`run.undeclared`, unchanged); the mutator's write set is attributed to the run when it holds a mutator.
- Texts: `admit.open` reworded (it no longer says "mutates the workspace"), new `observed.published`.
- No `source` edit: removal is done in `snapshot.ts` after the guarded publish, so SC5s2 does not depend on the 🎯️source file that SC3s3 and a peer (`snapshotGeneratedTargetV1`) both edit (see 5).

The 13 classifications (SC5s1, 12 `📋️project.json`, each `metadata.semio.cache`): native-coverage and Play `select` diagnostic (measures-environment, reads-caller-input); browser-acceptance (norm, remodel), browser-oracle-check, bim guest-instance-check, volleyball test-browser and test-production `live/drives-running-process`; puzzle test-guest-io and storage `test` `live/exercises-host-resources`; native-transpile `build` `managed-output/outputs-in-managed-store` (writes to the products cache partition); child-group-pins-check `deterministic/check-without-outputs`; wgpu generate-browser-closure `side-effecting/mutates-workspace` (refreshes declared browser modules in the tree, therefore `observed`).

## 3. Before / after (authored census, live checkout, 4,153 targets; oracle run over live with the 12 manifests applied)
| | SC4 | SC5 |
|---|---|---|
| none | 3,553 | 3,565 (verifies 3,053, host-resources 365, host-state 61, diagnoses 50, orders 28, managed 5, remote 3) |
| declared | 346 | 358 (+12 by generator contracts) |
| observed | - | 155 (166 - 12 contract + 1 classified) |
| resident | - | 75 |
| open (refused before start) | 254 | 0 |
Refused up front for lack of a model: 254 -> 0. Unbounded inputs 0 (unchanged), whole-cut closure 0.

## 4. Proof
Overlay `~/.l/3f08/boot-SC5` (live + SC1s1-3, SC2s1-4, SC3s1-3, SC4s1 + SC5; nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun `--timeout 120000`, pinned python 3.14; realpath guard on every copy, the hub link was never written through, deleted at the end).
- Law (`🧮️task-model/✍️writes/🧪️tests`, Python oracle `🐍️.py` own policy port, own contract reading, real process probes): 5 pass, 7,905 expects. 3,835 authored targets walked in the overlay (hub is a link): TS class equals oracle, 345 declared, 144 observed, 62 resident, 0 open, 39 contract-claimed targets all `declared` (equal to the oracle's list). The hub's 318 targets (and the 2 hub manifests of SC5s1) cannot be walked in an overlay: the oracle run over live with the manifests applied gives the table above (4,153 rows, 0 open, 0 unclaimed contract targets, 0 unbounded inputs).
- New probes: a mutator creating, rewriting and deleting files is covered; a server writing machine state only is clean; a server rewriting a source file is a violation; verifier and generator leaks are still found (the law can fail).
- Execution (`🏃️execution/🧪️tests`): 20 pass (observed and resident scenarios, a server with a match-all input is admitted, a server beside a build, binding of a resident to live with Python-derived command, cwd and environment).
- End to end (`📸️snapshot/🧪️tests/🏃️observed`, real `snapshotRunV1` digest run): 6 pass. Created + rewritten + removed files published (2 files, 1 removed; digests from the Python oracle), machine state never; peer edit of a removed file or of the closure refuses with nothing written; peer edit outside the closure publishes; a verifier that writes fails `run.undeclared` (en+de); a server is admitted, bound to live, publishes nothing. Red check: against the SC4s1 `snapshot.ts` the publication test fails.
- Regression: cut-run 4 pass, snapshot root 38 pass, frozen 39 pass, source 6 pass.
- Stage-restricted `tsc` over the 6 stage `.ts` (+ the touched tests): 0 errors.
- Not run: a real `repo run` of a mutator or server on a held cut (no snapshot base on this machine at load 45-60); the Rust mirror of the task model (does not expand inputs for admission); `repo graph` (broken here, lane GR1): the contract derivation was proven from the taxonomy and the real `generatorOutputOwners`, not from the inferred graph.

## 5. Notes for the landing and follow-ups
- Precheck at queue time: `SC3s3` itself prints `chain-conflict:🎯️source` and `conflict:🧪️tests` (a peer landed `snapshotGeneratedTargetV1` in `🎯️source/🟦️.ts` and its tests; SC3s3 needs a restage, 3 of its files do not merge: `🎯️source/🟦️.ts`, `🎯️source/🧪️tests/🐍️.py`, `🔣️.json`, `🟦️.ts`). Not touched here; SC5s1 and SC5s2 print OK and do not depend on those files.
- SC5s1 chains on SC3s3 only because the Play manifest (`🏢️semio-tech/🎡️play/📋️project.json`) is edited by both (base = SC3s3 tree).
- Follow-ups: the removed-file removal is a guarded delete after the publish (a crash in between leaves the publication done and the removal repeated by the next run); folding it into `snapshotPublishOutputsV1` once SC3s3 is restaged would make it one step. A mutator whose closure is unbounded would still be refused (`admit.inputs`), none is today. The 91 fixture generators could get exact outputs through taxonomy contracts one by one; they are `observed` until then, and the observation is the proof that they write only what they changed.
