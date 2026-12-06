ready to land: /Users/ueli/semio-wave-sp/1204/SC4/s1 (SC4s1, after SC3s1,SC3s2,SC3s3, 11 files); queued, precheck prints OK for SC4s1 (other lines print peer conflicts that are not this stage)

# SC4 (wave 13): every target has a typed write class, no run has a whole-cut closure

## 1. Finding (census of the 4,153 authored targets, independent Python port of the policy, equal to the TS inference on all 3,835 targets the overlay walks)
- Where targets come from: `📋️project.json` per owner, merged with `⚡️caching/🔣️policy.json` `targetDefaults`, then `targetPolicy` (`🕸️graph/📥️inference/🎯️target-policy`) records the cache decision, `generatorOutputOwners` adds outputs of generator contracts, `cachedOutputsAdmittedV1` turns a replayed producer without outputs into `side-effecting/mutates-workspace`.
- "3,808 declare no outputs" was ambiguous: `outputs: []` meant "writes nothing" for 3,000+ checks and "did not say" for the rest. SC3 could only find out late (`run.undeclared`, after the task ran).
- Unnameable inputs: no authored entry is unsupported (0). The only whole-cut closures were 2 pure ordering tasks of the root project (`build`, `prepare`, `noop`, default inputs `{projectRoot}/**/*` of project `.` is `**/*`).
- Found in SC3s1 while testing: outputs of a root-project task (`{projectRoot}/dist`, project root `.`) became `/dist` and were refused as `escapes`.

## 2. What the stage does (SC4s1)
- Schema first: `🧮️task-model/✍️writes/🧬️schema/🔣️.json` (closed `None | Declared | Open`, plus the authored `Policy` row table cache decision -> write class). `🧮️task-model/✍️writes/🟦️.ts` `buildTaskWritesV1(definition)`: declared outputs win; `noop` writes nothing; otherwise the cache decision of the inference decides; no decision = `open/undeclared`.
  - `none` (by class): verifies, orders, managed, host-state (`mutates-host-store`), live-state, remote, diagnoses, host-resources. `none` means "no workspace file by its class"; a write anyway still fails the run as `run.undeclared` (SC3s2).
  - `open`: `mutates-workspace` without outputs, `serves-until-stopped`, `no-cache-classification`, `undeclared`.
- Admission (`📸️snapshot/🏃️execution/🧾️admitted/🟦️.ts`, SC3s1 file): an `open` task or an input the plan cannot bound (`unsupported`, or a file input that matches every file) refuses the run before the first task starts (`admit.open`, `admit.inputs`, en+de, naming the task and the reason; the text names `SEMIO_SOURCE_SNAPSHOT_MODE=digest` as the thing to leave). The closure `"whole"` fallback is deleted: `closure` is always a file list (`snapshot.ts` end-of-run call simplified). A `noop` task without outputs reads nothing (`ordersV1`), which is exactly the 2 root tasks.
- Root-project fix: `{projectRoot}/` now resolves to nothing for project `.` (was `/`).
- No inference edit and no manifest edit: the decision the inference already records is the single source; nothing is hand-listed, no allowlist exists.

## 3. Before / after (authored census, live checkout, 4,153 targets)
| | before (SC3) | after |
|---|---|---|
| targets with a typed write class | 0 | 4,153 |
| `none` (write nothing by class) | unknown | 3,553 (verifies 3,052, host-resources 357, host-state 61, diagnoses 48, orders 28, managed 4, remote 3) |
| `declared` (exact outputs) | 346 | 346 |
| `open` (refused before start) | unknown, failed late | 254 (mutates-workspace 166, serves-until-stopped 75, undeclared 12, unclassified 1) |
| whole-cut closure (unsupported or match-all input) | 2 targets (+ any unsupported at run time) | 0, and the fallback no longer exists |
| root-project `{projectRoot}/..` outputs | wrongly refused | admitted |
The 254 are listed with reason in `/Users/ueli/semio-wave-sp/1204/SC4/open-writers.txt`. 103 are `🏭️generator*` targets (`generate`, cache false, authored `outputs: []`); whether the generator contracts add their outputs at inference could not be measured here: `repo graph` fails on this machine (`closure-missing:dbfcd833... build-input-closures leaf is not on this machine`, fresh and `--graph-policy=current`), so the inferred graph was not read. Those that have contract outputs are `declared` after inference; the rest are the follow-up (declare outputs in the generator contract).

## 4. Law (independent oracle)
`🧮️task-model/✍️writes/🧪️tests` (5 tests, 7,827 expects) with `🐍️.py` (standard library only, own policy port, own tree digest walk):
- every cache class/reason of the cache schema maps to a write class equal to the oracle, valid under the closed schema, none falls to `undeclared`;
- real processes run by the oracle in a scratch tree (7 probes): reader, machine-state writer, exact generator are clean; a generator that also writes `src/leak.ts`, a verifier that rewrites `README.md`, a diagnostic that deletes `src/a.ts` are found (negative controls: the law fails when it should); an open `format`-like task is refused by admission;
- every authored target: TS class (policy + `targetWithDefaults` + `cachedOutputsAdmittedV1`) equals the oracle's; no authored input is unsupported or match-all (0 targets; the test fails with the ids otherwise).
Execution test (SC3s1 files) 18 pass (was 9 scenarios): open writer, continuous server, verifier, host-state setup, no decision, match-all input, unsupported input, declared writer with mutating class, ordering task, root project outputs; oracle rewritten independently.

## 5. Proof
Overlay `~/.l/3f08/boot-SC4` (live + SC1s1-3, SC2s1-4, SC3s1-3 + SC4s1; nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun, pinned python 3.14; realpath guard on every copy, hub link never written; deleted at the end).
- law 5 pass; execution 18 pass; cut-run 4 pass; snapshot root 38 pass; source 6 pass; declared-inputs 2 pass; cache-law 1 pass.
- Red check: SC3s1 admitted file against the new execution fixture fails (unsupported-input, open-writer, ...).
- Stage-restricted `tsc` over the 6 stage `.ts`: 0 errors.
- Not run: a real `repo run` on a held cut (no snapshot base at load 55-60); the Rust mirror of the task model (`🧮️task-model/🦀️.rs`) was not changed (it does not expand inputs for admission).

## 6. Follow-ups
- Owners of the 254 `open` targets: give generators outputs through their contract, add a cache decision to the 12 undecided `cache: false` targets, leave `serve`/`dev` as live-only.
- Hub (symlinked in overlays) targets are not walked by the in-overlay law; the live run of the oracle covers them (4,153).
