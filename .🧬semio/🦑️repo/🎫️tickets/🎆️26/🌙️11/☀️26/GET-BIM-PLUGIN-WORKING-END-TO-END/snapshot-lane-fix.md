# Snapshot lane fix (exit 75 in `build:source-admission`)

All paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/` (`S`) unless noted.

## Root cause (with evidence)

The lane was **not** removed or recycled mid-run, and no second command was involved. The failure is deterministic.

1. `S/🔣️.json` listed `roots: ["🧰️framework"]` only. The land overlay (`🚉️land/🔣️.json`) lists `🧰️framework` and `.storybook`, so the snapshot closure lacked `.storybook` (`ls /Users/ueli/.l/3f08/s/main` has no `.storybook`, while the live root has it, last changed Nov 25).
2. Tool code imports from `.storybook`: `🎛️commands/🛠️dev`, `✅️verify/🎨️storybook-freshness`, `🏗️build/📖️storybook/🧰️preparation/🕸️engines` (`.storybook/📖️stories/🧭️coordination/🟦️.ts`) and `ui/.../🧹️lint` (`.storybook/📖️stories/🧹️linting`).
3. The child of `repo cargo` runs with `SEMIO_WORKSPACE_ROOT` set to the lane. `captureNxAuthorizerSourcesV1` (`⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts`) walks the tool closure, gets `ENOENT` on `<lane>/.storybook/...` and `membershipChangeV1` takes every `ENOENT` for "the tree moved". It becomes `concurrentEditV1("vanished")`. The churn layers then retried 4 attempts times 6 restarts and exited 75 with "another process edits it continuously". `stall-9.log` shows the same path (`.storybook`, `📖️stories`, `🧭️coordination`) failing in every one of the 6 restarts, including after the capacity grant was taken over, which a race cannot do.
4. `ledger voids.jsonl`: the run began 01:09 (`repo-2.lane.json` 01:09:15) and ended 01:22:04 after 769 s. B (`repo run ...`, `digest` mode) never touches a lane directory, so it was a bystander.

"The `repo-2` directory no longer exists" is a second, independent bug: `snapshotPruneV1` aged a lane by `<lane>.manifest.json`. A lane in advance form (journal refresh) has `<lane>.lane.json` and no manifest, so its age was `0` and every unheld lane was deleted by whichever command ended next. That removes the lane (and with it the cheap incremental refresh), but only after the lane's own lease was released.

Latent lease bugs found on the way (all cause a lane to be shared or removed under a live command):
* `snapshotTakeLaneV1` created the lock with `mkdir` and then wrote `owner`; a concurrent taker that read the lock in between saw no owner, took it for dead, removed it and took it too (two commands, one lane, `rmSync(directory)` in `snapshotRefreshLaneV1`).
* Prune listed unheld lanes and removed them later without holding anything (time-of-check, time-of-use).
* `snapshotSeedV1` cloned a donor lane without holding it.
* Nothing at the rewrite sites (`snapshotCaptureV1`, `snapshotRefreshLaneV1`) checked that the caller holds the lane.

## The fix

(a) A lane in use is never removed, recycled or rewritten
* New `S/🔒️lease/🟦️.ts`: a lease is a folder that appears whole in one `rename` (owner file inside before it has its name), taken over from a dead pid by moving it away in one rename that one taker wins; released only while it still names the releaser; `snapshotLeaseGuardV1` refuses with `snapshot-lane-busy: <lane>` unless the caller holds the lease; crashed takers' staging folders are swept.
* `snapshotTakeLaneV1`, the base lock (`snapshotWithBaseLockV1`), `snapshotSeedV1` (donor), `snapshotPruneV1` all use it. Prune takes each candidate's lease for the removal, ages a lane by its newest manifest/`lane.json`/receipt, and removes the companion files too.
* `snapshotCaptureV1` and `snapshotRefreshLaneV1` (the two places that rewrite a lane in place) run under the guard.
* Assumption: one command per process (the CLI door). A process that runs several commands at once must use distinct lane names.

(b) Admission no longer reads its own snapshot problem as a concurrent edit
* New `S/🧯️fault/🟦️.ts` (`snapshotFaultOfV1`, `SnapshotFaultErrorV1`, EN+DE texts `fault.lane-gone`, `fault.outside-closure` in `S/📖️texts/🔣️.json`). The authorizer walk calls it before turning an `ENOENT` into `vanished`: the error has no `ENOENT` code, so no retry layer takes it and the command stops at once naming the cause and the fix. A path missing from the live tree too is still classified as before.
* I did not add in-child re-materialisation of a private lane: the child's checkout is the lane, so replacing it under a running child is the very hazard fixed in (a). With the lease in place the lane cannot go away; if it does, the command stops with the precise message and the next run takes a new lane.

Closure and the NeverInput roster
* `.storybook` belongs in the closure: it is tracked source that the repo tool imports (a peer already added it to `S/🔣️.json` `roots` while I worked; `closureKey` now also folds in the roster, and the existing law test "the closure rule covers every root of the land overlay" keeps the two root lists aligned).
* The closure now also reuses the roster `🕸️graph/🧭️roster/🧬️schema/🔣️.json` (`neverInputDirectoryV1`, `NEVER_INPUT_V1.fileInfixes`) through `snapshotExcludedV1`, in the listing (`snapshotEnumerateV1`) and in the journal rule (`snapshotInClosureV1`); no second list. That keeps ignored output (`local`, `reports`, `target*`, `.tmp*`, `*.log*`) out of the digest and out of the "40 of 44574 files changed" count.

## Changed files

New
* `S/🔒️lease/🟦️.ts`, `S/🔒️lease/🧪️tests/🟦️.ts`, `S/🔒️lease/🧪️tests/🔣️.json`, `S/🔒️lease/🧪️tests/🐍️.py`
* `S/🧯️fault/🟦️.ts`, `S/🧯️fault/🧪️tests/🟦️.ts`
* `S/🧪️tests/🔒️lane-in-use/🟦️.ts`, `S/🧪️tests/🚷️closure-roster/🟦️.ts`

Changed
* `S/🟦️.ts` (take lane, prune, capture guard, seed lease, `snapshotExcludedV1`; `snapshotAliveV1` moved to the lease module)
* `S/⏩️advance/🟦️.ts` (base lease, refresh guard, roster in closure rule and key)
* `S/📖️texts/🔣️.json` (two fault texts)
* `S/🧊️frozen/🧪️tests/🟦️.ts` (the "held lane is no donor" test planted an empty `.lock` folder; it now plants an owner, since a lease without owner is stale by definition)
* `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts` (two lines: fault check before `vanished`)

## Tests

Run with the managed bun directly (`.cache/b/t/m/bun/<sha>/bun test <files>`), 72 pass, 0 fail across the 8 snapshot test files, plus `🚉️land/🧪️tests/🟦️.ts` (67 pass):
* lease: 8 racing processes on a free lease and on a dead owner's lease give exactly one winner; scenario table answered identically by the lease and an independent Python evaluator; release never removes another's lease; guard refuses with `snapshot-lane-busy`; sweep.
* lane in use: prune skips a held lane (age and surplus) and removes a dead one with its files; a lane in advance form lives while its `lane.json` is young; a second command gets `h95-2`, capture and refresh of the held lane refuse and leave its tree untouched; two real concurrent `snapshotRunV1` processes each read their own complete tree to the end.
* fault: lane-gone, outside-closure, absent-from-both, not-a-snapshot-run, bilingual message, never a membership change.
* closure roster: listing and journal rule agree with a Python walker over the same roster, `.storybook` kept.

`repo test-file` could not run these: the suite `build-source-closure` has `scratch: "checkout"` and a peer's uncommitted change lowered `maximumRootLength` from 90 to 56 in `🧰️framework/🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🔣️.json` (and added `deepestBelowRoot`); every file of that suite now fails with "Short test sandbox root required" before bun starts (the roster test, a different suite, passes through `repo test-file`). That is independent of this fix; I did not touch it.

Not run: the long `repo cargo` build itself. The `.storybook` path is covered by the peer's new root plus the new fault test; confirm with one `repo cargo ...` once the sandbox limit is settled.

## Follow-up: "Cargo workspace path escapes repository: ../../../../Documents/semio/..." (stall-12.log)

Source admission passed this time, so the `.storybook` fix holds. The new failure is a different, real bug in the snapshot lane design, not a regression of the lease work.

Root cause: the lane links the heavy members of the Rust roots (`✏️s/🔌️plugins`, `node_modules`) to the live tree instead of copying them. The command was started in `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`; `snapshotRunV1` maps that cwd into the lane (`<lane>/✏️s/🔌️plugins/...`), but that path goes through the link, so the child's `process.cwd()` is the live physical path `/Users/ueli/Documents/semio/✏️s/🔌️plugins/...`. The Cargo workspace code then takes `relative(<lane root>, <live cwd>)`, which is `../../../../Documents/semio/...` (lane `/Users/ueli/.l/3f08/s/repo` is four levels below `/Users/ueli`), and `directory()` / `physicalPlan()` in `🗂️workspaces/🦀️cargo/🟦️.ts` rightly refuse it ("escapes repository"). A lane path and a live path were mixed, and the lane could not hold the crate anyway (it also refuses symlinks in manifest ancestry).

Fix (`snapshotHeavyMemberOfV1` + `snapshotRunV1` in `S/🟦️.ts`, text `heavy.live` EN/DE): a `root`-mode command whose working directory lies in a heavy member runs in `digest` mode: in this process, on the live tree, bound to the digest, with the live workspace root, so every path resolves live to live; any other command keeps lane to lane. The notice says so. I did not guess a lane that copies the plugin tree (it is the member excluded for size) and I left `workspaces/🦀️cargo` untouched: its refusal is correct and is what caught the mixed paths. Limit: a command started elsewhere that names a path inside a heavy member (for example `--manifest-path ✏️s/🔌️plugins/...`) still sees the linked member as live content; that is the existing contract of heavy members.

Tests: `S/🧪️tests/🪨️heavy-cwd/🟦️.ts` (3 tests: recognition of heavy cwd; a nested workspace below a heavy member with a lane that links the member like `landLinkWorkspaceV1` runs inline in digest mode with no lane child; a nested workspace below a copied member runs in the lane and its cwd and `SEMIO_WORKSPACE_ROOT` stay inside the lane root). All 8+1 snapshot test files pass with the managed bun (75 tests). I did not re-run the `repo cargo ... -p semio-s-artifact-bim-model-gestures-tests --lib` build.

Changed: `S/🟦️.ts`, `S/📖️texts/🔣️.json`; new: `S/🧪️tests/🪨️heavy-cwd/🟦️.ts`.
