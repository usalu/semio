ready to land: /Users/ueli/semio-wave-sp/1205/FI1/a (12 files, queued as FI1, no `after`; precheck FI1 OK; first vertical slice of the theme: retryable exit 75 for loads of half-written modules; the freeze itself is follow-up 1)

# FI1 (12/05): freeze the implementation, not just the source

## Dedupe (what already exists, what I extended)
- N1 (landed) made every pinned invocation hold facts by the digest it loaded (`implementationPinnedV1`, registry reads). That freezes *facts*, not *module loading*.
- `🏛️sealed` (snapshot store, trampoline, partition pin `SEMIO_SEALED_PARTITION_PIN` inherited by children) already freezes the whole implementation, but its policy `defaultMode` is `live`, `repo land` never promotes, and agents that edit the tool run `live`. With the default `live` nothing is frozen: services, Nx owner tasks and children import from the live tree.
- `🧷️format-stamps` already maps half-edited loads (`BuildMessage`, `ResolveMessage`, `Export named`) to class `half-edited-module` = exit 75, and `🕸️graph/…/🚧️source-failure` has `replicaUnsettledV1` for owner *project* sources. Nothing covered a fault thrown by the top level of a *tooling* module (a schema key that is not there yet), and the Nx owner task never printed the class text, so the run's tail classification ended in 1.
- Queue: TC1o (format-stamps `🟨️.d.mts`) and H445A0p (format-stamps schema, bootstrap texts) touch the same files; my edits are on different lines, the precheck merges them (FI1 OK). No parallel module was built: the new file is a sibling of `isHalfEditedModuleLoadV1`.

## Measured blocker
- PDF ticket `📓️graph-service-startup-failure.md`: a module landed before its schema (`schema.definitions.ReusePolicy.const` is undefined at module load); four service starts died with `Internal error` (exit 1, `refuseInternalV1`), and the same shape in an Nx owner task fails the run with 1 although a fresh process cures it.
- Before/after on real code in a clone overlay (`🧰️scripts/FI1/probe.mjs`: a fresh module in the tree reads a schema key that is missing; real loader fault, real stat, real `surfaceOwnerFailureV1`, real `failureChurnOfTailsV1`):

| | fault classified | Nx task tail class | run exit |
|---|---|---|---|
| before | none | none | 1 |
| after | `load` (half-edited module) | `half-edited-module` | 75 |

## Change (12 files)
1. `🧷️format-stamps/🪟️settled-load/🟨️.mjs` (+ `.d.mts`): `createSettledLoadV1({roots,now,modified})`. A fault of a declared kind (`TypeError`, `ReferenceError`, `SyntaxError`) whose first stack frame is a module top level (a frame without a function name) in a file of this implementation tree (not under `node_modules`) that was written, changed or removed within 60 s is a settled-load failure. Write time = max(mtime, ctime) because the replica may keep the source mtime. A fault inside a function, a file outside the tree, an aged file or an undeclared kind stays a failure.
2. `🧷️format-stamps/🧬️schema/🔣️.json`: policy `loadFailure.settledLoad` (names, window, excluded segments), schema-first.
3. `🧷️format-stamps/🟨️.mjs` + `🟨️.d.mts`: `isHalfEditedModuleLoadV1` and `staleImplementationOfV1` take the judge as a seam (default: this tree). Every birth handler, slice worker and scheduler call site that already used these now ends 75.
4. `⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧯️surface/🟨️.mjs` + bootstrap texts (`nx.owner-task-reload`, en/de): a failed owner task whose error classifies as a half-edited load prints the declared restart line, so `settleNxRunV1` raises the stale-implementation error and the run exits 75.
5. Tests: `🧪️tests/🪟️settled-load` (17 vectors in a schema-checked JSON, independent Python oracle, real loader faults on real files, classification through `staleImplementationOfV1`), and 2 new tests in the surface test (real `BuildMessage` -> restart class in both languages; other faults print no class).

## Proof (overlay `~/.l/3f08/boot-FI1`, proof slot, nice 15)
- `settled-load` 5/5, surface test 6/6 (both new files in the stage).
- Regression in the same overlay: `🔁️implementation-edit` and format-stamps `🧪️tests/🟦️.ts` green except `the wiring stays in place` (reads `⌨️command/📥️entry/🟦️.ts` for a string a peer removed: red on live too, `grep -c` = 0). The failure-tail transcript test needs the whole repo root for its Python oracle and times out in a minimal overlay (not run to a verdict).
- `settled-load` + surface tests re-run after the last edit: 11/11. Stage-restricted `tsc` (both test files, overlay): no error from the new code; the 3 left in the surface test (lines 5, 40, 41) are in lines of the live test file.

## Follow-ups (numbered, not done here)
1. **Freeze the implementation per command (the core of the theme).** Flip `🏛️sealed` `defaultMode` to `sealed` with `promotion.rule=explicit`, make `repo land` run `SEMIO_REPO_SEAL=promote` after every landing that touches the tool, and let the agent that edits the tool opt in with `live`. Then every `repo` child (graph service, owner, task) inherits `SEMIO_SEALED_PARTITION_PIN` and runs the command's pinned snapshot, and a half-written peer edit can no longer reach a command at all. Needs AW1 (atomic multi-file publication) first so promotion captures a settled tree; needs a chain proof across the land gates.
2. `run`/`run-many` are snapshot mode `digest` (they run on the live tree): bind the *tool code* of these commands to the snapshot cut as root-mode commands already do (`SnapshotToolV1`).
3. Graph service start: when a lost start's log tail names the `half-edited-module` class, restart without spending a `HOST_LOST_START_RESTARTS_V1` attempt and report exit 75 when the budget ends (the module-then-schema gap in the evidence was 8 min, longer than any mtime window; only 1 and 2 remove it).
4. Resident hosts that run for days keep the digest they booted with (N1 open item): route new work to a fresh generation.
