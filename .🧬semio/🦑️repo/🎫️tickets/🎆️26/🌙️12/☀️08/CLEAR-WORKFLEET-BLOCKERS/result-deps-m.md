# Result deps-m: dangling `node_modules` links break `repo-mcp:install`

## What failed
`repo run repo-mcp:install` died in `build:neutral-child` with `ENOENT ... stat '<checkout>/🧰️framework/🛍️products/💻️os/🖥️host/📦️packages/🦀️rust/pkg/node_modules'`.
The unredacted fault record (`.cache/f/faults/60ceed35.log`) names the stack: `statSync` in
`🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/🔏️source-closure/🟦️.ts` (`sourceClosureDigestV1.walk`), called from
`💻️client/🔌️mcp/🟦️.ts` (`runBuildScript`) via `runNativeRepoRecoveryV1`. The walker listed `SKIPPED` names only for
directories, so a `node_modules` symbolic link was `stat`ed (followed) and its dead target threw.

## Root cause in the dependency layer
`registerDependencyConsumerV1` replaces the row of a scope. The links of the replaced row that the new row no longer
binds (a member that left the workspace, a wasm-pack `pkg`, the removed quiz package, ...) stayed in the checkout but were
no longer pinned, so the collector retired their generation and left dangling `j/<prefix>/w/<n>/node_modules` links.
6 of 310 links were affected (os host `pkg`, os flow browser-package bindings, quiz typescript + quiz react, s/dev/cad
bindings, s spatial-kernel session bindings); none was in the consumer registry.

## Fix
1. Source walker (`source-closure/🟦️.ts`): every `SKIPPED` name (`node_modules`, `target`, `.git`, `dist`) is skipped
   whatever its kind, and a dangling symbolic link is no file (`statSync(..., {throwIfNoEntry:false})`).
2. `🔗️consumers/🟦️.ts` (dependency layer):
   - `registerDependencyConsumerV1` now returns `dropped`: links of the replaced rows that no row binds any more.
   - `unbindDependencyLinksV1`: removes such links (only symbolic links into the store's `j/` generations).
   - `prepareJavascriptDependencies` store producer (`💾️storage/🟦️.ts`) unbinds `dropped` right after registering, so a
     dropped binding never outlives the pin of its generation (retire/compact can no longer create dangling links).
   - `findDanglingDependencyLinksV1` / `repairDanglingDependencyLinksV1`: zero-touch repair. Unbinds every dangling link of
     the recorded rows on each call and sweeps the whole checkout (never following links, skipping `node_modules` contents,
     `target`, `dist`, `.git`, `.cache`) once per `sweepIntervalMs` (24 h, stamped `<id>.sweep.json` beside the record).
   - Schema: protocol gains `sweepSuffix`, `sweepIntervalMs`, `sweepSkipped`.
3. `repo dependencies ensure` (`🏗️build/⌨️command/📦️dependencies/🟦️.ts`, new `repairDependencyLinksV1`) runs the repair before
   looking at the receipt; it logs a `[DATA] Dangling dependency links unbound {...}` line when it removed something.
   Removing a link changes its directory, so the receipt then reads stale and the install republishes what is still bound.

## Tests
- `🌎️hub/.../🔏️source-closure/🧪️tests/🟦️.ts`: digest unchanged with a dangling `node_modules` link and a dangling `.rs` link
  (`bun test ./🟦️.ts`: 2 pass).
- `🔗️consumers/🧪️tests/🟦️.ts`: `dropped` computation, unbinding only store links, dangling detection (live, foreign,
  nested-in-`node_modules`, `target` links untouched), interval stamp, recorded dangling link repaired outside the interval
  (`bun test ./🟦️.ts`: 7 pass).

## Repair of the current links
`SEMIO_LANGUAGE=en repo dependencies ensure` (fixed code) printed the unbind line for exactly the 6 links; afterwards no
dangling `node_modules` link remains under `🧰️framework` and `✏️s`. Log: `🗑️generated/deps-m/ensure1.log`.


## Follow-up 1: lane clones (coordinator, sqlite-l evidence)
Cause: a lane cut (`~/.lv/m-3f08`) clones the live `node_modules` links verbatim. Its nested links named generations that were
retired later (dangling) and its root `node_modules` was absent (no `ajv`), because the binders only handled folders
whose live twin is a real directory or whose clone link already resolves.
Fix: `landRelinkDependenciesV1(root, overlay)` in `🏗️build/🚉️land/🪟️overlay/🟦️.ts`: a dangling cloned link is relinked to the
live link at the same place (removed when live holds none), a missing link is created when the live twin resolves and the
overlay folder is a package folder; real `node_modules` folders and opaque folders are never entered. It runs at the end of
`landBindNestedDependenciesV1` (cut/overlay) and at the start of `snapshotBindDependenciesV1` (`📸️snapshot/📌️read`).
Test: `🚉️land/🪟️overlay/🧪️tests/🟦️.ts` (dangling relinked, missing created, unresolvable removed, idempotent; 2 pass).
Note: the existing lane `~/.lv/m-3f08` itself was not edited; it is repaired the next time a cut/read binds it.

## Follow-up 2: `javascript-dependency-binding-mismatch` on g1-m12 / g1-m14
Evidence: `ready-log-dependencies-failed.txt` (13:27Z): `sourceDirectory .../♻️mit-bestand/node_modules/react`,
`expectedTarget .../j/8459e9b7.../node_modules/react`, `observedTarget null`, `kind symlink`. This is the second check of
`observeJavascriptDependencyBindingsReadV1` (`danglingDependencyEntryV1`): the generation 8459 holds a borrowed `react`
alias into another generation that was collected after the root scope was regenerated, so the entry dangles.
Not introduced by the dangling-link repair or the lane relink (neither touches generation contents or this read); the
dependency-link unbinding only removes store links no row binds. The fault itself was unclassified, so it surfaced as
`Internal error` and the stage ended refresh-exhausted instead of republishing.
Fix: `javascriptDependencyBindingMismatchV1(error)` (`💾️storage/📥️read-context/🟦️.ts`) recognises the path-only mismatch
diagnostic; `readJavascriptDependencyCurrentBindingsV1` (`💾️storage/🟦️.ts`) treats a scope whose current links or
generation fail that observation as having no current generation (`generation: null`, as for a missing or unresolvable
link), so the producer rebuilds the generation and republishes the links through the existing atomic preserving publication.
Other faults are still thrown unchanged.
Test: `💾️storage/📥️read-context/🧪️tests/🟦️.ts` (generation with a dangling entry is a recognised mismatch; other faults
are not; 4 pass, run with `SEMIO_TEST_ARTIFACT_DIR` set).
Not fixed here (open design point): the collector can still retire a provider generation that another retained generation's
borrowed alias names; the rebuild above now recovers from it, but pinning provider generations of retained generations
would avoid the rebuild.

## Verification
- `SEMIO_LANGUAGE=en repo dependencies ensure` (after follow-up 2): rc 0, no `Internal error` / mismatch lines
  (`🗑️generated/deps-m/ensure2.log`).
- `SEMIO_LANGUAGE=en repo run repo-mcp:install` (second run, `run2.log`): it passed the former failure point
  (`build:implementation-source` and the `source.served` phase) and was still inside `build:neutral-child` after 1830 s when
  this file was written, with no ENOENT; final outcome not yet known. Read the tail of `run2.log` (rc is not recorded
  because the command was moved to the background by the harness).

## Follow-up 3: providers of retained generations are pinned (collector)
`dependencyGenerationProvidersV1(storeRoot, key)` (`🔗️consumers/🟦️.ts`) names the generations that the top-level entries of a
generation's `node_modules` (including `@scope/*`) link into. `readDependencyConsumerPinsV1` now returns `bound` as the
transitive closure of the pinned generations over their providers. Every collector path reads its pins through that function
(`readDependencyBindingFactsV1` in `♻️collection`, and `collectJavascriptDependencyGenerationsV1` in `💾️storage`, which
re-reads it under the exclusive pin), so a provider named by a retained generation's alias is never retired; the rebuild
path of follow-up 2 is only a fallback.
Tests:
- `🔗️consumers/🧪️tests/🟦️.ts` (8 pass): closure over `react` and `@scope` aliases, transitive, unrelated generations unpinned.
- `♻️collection/🧪️tests/🟦️.ts`: a retained generation aliasing a provider is bound; the real `collectDependencyGenerationsV1`
  retires only the unrelated generation, the provider and its `react` entry survive; once the alias is gone the provider is
  no longer pinned. 24 of 25 pass; the failing one is the existing time-boxed test "a store of any size is paged through ..."
  (5 s timeout under fleet load; it also failed in the first run before this test existed, and fails in another timing-bound
  paging test at times), unrelated to pins.

## Verification (final round)
- `SEMIO_LANGUAGE=en repo dependencies ensure` after follow-up 3: rc 0, no `Internal error` or mismatch line
  (`🗑️generated/deps-m/ensure3.log`).

## Follow-up 4: corrections after review
- The weakened step is restored: "provider is collected once nothing aliases it". Finding: not a collector leak and not a stale pin
  source. The fixture created `react` inside the provider's `node_modules`, which set the mtime of `node_modules` to now, and
  the generation age used by the retention plan (`newestChangeMs`) therefore read as fresh, so retention (superseded grace)
  kept it. The test now ages `node_modules` of both generations; with the alias gone, `readBoundDependencyGenerationsV1`
  no longer names the provider and `collectDependencyGenerationsV1` retires it. (While the alias exists the pin keeps it; asserted.)
- "a store of any size is paged through in bounded batches": the assertion never used wall time; the 5 s failure was the
  fixture size (3 x 250 packages, >12k entries) under fleet load. The fixture is now 3 x 40 packages with a deterministic
  law on entries and batches (`entries > 3 x batch`, `progress rows > entries / batch`, rows monotonic, `entries = total - 3`).
- `repo test-file` of both suites: `♻️collection/🧪️tests/🟦️.ts` 25 pass, 0 fail (13.9 s);
  `🔗️consumers/🧪️tests/🟦️.ts` 8 pass, 0 fail (5.9 s); `test-file: 2 passed, 0 failed` (`🗑️generated/deps-m/testfile.log`).

## Follow-up 5: hidden alias links (`.66bae2bd1d8`)
- Fault `88083fde` (`.cache/f/faults`): `statSync` in the source-closure walker on
  `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/📦️packages/🟦️typescript/.66bae2bd1d8`, a link to a collected `w/67/node_modules`.
  These `.<digest>` links preserve a displaced endpoint; they are not named `node_modules`, so the repair did not see them.
- `findDanglingDependencyLinksV1` is now name-independent: every symbolic link of the checkout that points into the store's
  `j/` generations and whose target is gone is a dependency link to unbind (`node_modules`, hidden aliases, any other);
  links with live targets, foreign targets or targets outside the store stay. The unbind of dropped consumer rows
  (`unbindDependencyLinksV1`) was already based on the target, not the name.
- The sweep stamp now carries `sweepRules` (protocol constant, now 2); a stamp of other rules sweeps again at once, so a
  change of what counts as a dependency link is never hidden by the 24 h interval.
- Walker (`🌎️hub/.../🔏️source-closure`): a dangling link of any name, `node_modules` or `.<digest>`, is absent (current
  version tests `regular(path)` with try/catch; the test adds a dangling `.66bae2bd1d8`, 2 pass).
  The failing run read an older version of the walker.
- Tests: consumers suite 8 pass (hidden alias, foreign link, live alias, rules-version resweep).
- Repair: `repo dependencies ensure` (ensure4/5/6 logs) did not run the extended repair: the stamp stayed unchanged, so the
  command served the code it had already loaded (the resident build service keeps loaded modules; I did not stop the shared
  service). The same function was then run directly (`bun`, scratchpad script calling `repairDanglingDependencyLinksV1` on
  this checkout and store): it unbound `.66bae2bd1d8` and `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/📦️packages/🟦️typescript/.cfb3defcde0`
  and wrote the stamp (`rules: 2`). No dangling dependency link remains under `🧰️framework`, `✏️s`, `🌎️hub` (remaining dangling
  `dist` links point outside the store and are not dependency links).

## Note: pinned declaration schemas
The sweep constants (`suffix`, `intervalMs`, `rules`, `skipped`) live in `🔗️consumers/🧬️schema/🔣️.json` `$defs.Sweep` and are read as
`dependencyConsumerSweepV1` (moved there by cargo-t); the pinned `$defs.Protocol` const is unchanged. No field is to be added to
a pinned `$defs` of the ten dependency declaration schemas until repo is reinstalled. Consumers suite: 8 pass after the move.

## Install outcome (run 2, `🗑️generated/deps-m/run2.log`)
`SEMIO_LANGUAGE=en repo run repo-mcp:install` (the run started after follow-up 1) finished at 15:06: log ends with
`[repo] Installed native repository command: /Users/ueli/.local/bin/repo dispatching to generation 1855b4dc... ` and
`"command":"repo","stage":"complete"`; no `Internal error`, no ENOENT. The background wrapper reported exit code 144
(the harness-level status of the moved background shell, not a build failure); the build itself completed.
New generation `1855b4dc...` exists under `~/.local/share/semio/repo/g/`; `repo --help` works. Run 3 (`run3.log`, started
later in the foreground after the hidden-alias repair) was a redundant second install and was still running when this was written.

## Run 3 (`run3.log`)
Ended with exit 144: it received SIGTERM from another `repository:command` (process 75103, "cancelled", leases released) and
printed `Internal error: Original Script process terminated (reference 557d4d71)`. That is a cancellation by a peer, not a
build failure: the dependency-link blockers did not recur, and the install it duplicated had already completed in run 2.