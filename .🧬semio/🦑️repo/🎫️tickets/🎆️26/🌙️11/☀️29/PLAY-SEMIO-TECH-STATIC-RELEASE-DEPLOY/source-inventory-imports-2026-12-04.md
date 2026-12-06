# source.inventory.imports audit (2026-12-04)

Read-only. Log evidence comes from `🗑️generated/release-build-2026-12-04-attempt1.log` (the 10.7 MB log of the run in question; `release-build-2026-12-04.log` was overwritten by a newer run at 22:09) and earlier release logs. Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`.

## Verdict

The 2,043 s is not time spent in `source.inventory.imports`. The line `[repo] still working after N s; last phase started: <phase>` prints N as the age of the process and the last phase that was started, not the phase that is running. The phase has no end marker in that line. The imports phase is synchronous and ends within about 30 s of starting. The remaining ~2,000 s is `build:dependencies` (dependency generation adoption and binding), followed by the graph read. That is the other agent's area and I did not touch it.

## Evidence from the logs

- The label is the last-started phase. `🏗️build/🚪️door/🔣️.json:27` defines the text as "last phase started: {phase}". `🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs:53,60` expects an optional `(done)` suffix that the door line never prints.
- attempt1 timeline:
  - Line 150: heartbeat at 231 s, label `graph.host.plan`.
  - Line 161: `build:source-admission · Admitting the sources of the build`.
  - Line 365: `build:implementation-source`.
  - Lines 381-382: dependency generation receipt stale (`binding-changed`).
  - Line 393: heartbeat at 261 s, label `source.inventory.imports`.
  - Line 407: `build:dependencies` starts.
  - Line 423: heartbeat at 291 s, label still imports.
  - So capture plus imports take at most about 30 s (231 s to about 262 s). Nothing in between waits on the imports phase.
- Between line 407 and the end of the file, 54,473 `repository:command` script rows appear. They are `dependencies:store-ownership:*`, `javascript-preserving-source:*` and `javascript-rechecking-preservation-source:*`, and 123 `Store dependency binding profile` rows (lines 12814-43996) interleaved with `generation adopted ... donor fleet` per scope (lines 1213, 2855, 4363, 5869, 7329, 8757, ...). The per-binding `wallMs` values sum to only 14.8 s, so the wall time is spent between bindings, in the store-ownership walks and the exclusive resource waits, under the memory-starved host (`[capacity] waiting ... swap is crowded`, lines 4-87).
- "Waited N s to read the project graph slice. The host warden is holding the worker (guard, signal pressure)" (lines 31-43) shows the warden holding the graph worker during the first 20-30 s. It is not tied to the imports phase.
- The heartbeat counters 177 / 571 / 1833 s at lines 42478-42480 are three concurrent door processes. Restarted ones begin again at `graph.host.plan` (5 s, 10 s, 20 s), which matches the dependency-binding exit 76 restart loop.
- The same artifact in every earlier log. Maximum "imports" heartbeat age per log: after-compiler-growth 20,061 s; play-lane-n-puzzle-store 30,202 s; after-preemption 24,652 s; frozen-2026-12-04 3,285 s; after-stdio-route 2,180 s; refreshed-5120 470 s. A single synchronous import scan cannot take 8.4 hours, so the label is proven stale. In the frozen log, `source.capture` was the label only once (159 s).

## What the phase does

`📥️source/🔏️closure/🏗️compiler/🟦️.ts:27` (`capture`):

```
profilePhaseV1("source.inventory.imports",()=>nxAuthorizerCapturedImportsV1(root,captured))
```

It runs after `source.capture` (line 21, `captureNxAuthorizerSourcesV1`).

1. `nxAuthorizerCapturedImportsV1` (`⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts:326`) returns `capturedImports.get(source)` when the capture preloaded the edges. Otherwise it calls `nxAuthorizerImportProjectionV1` (line 317). That function loops over every captured file (line 319), decodes UTF-8, strips the shebang, and runs `scannedImportRowsV1` -> `closureLiteralSitesV1` (line 54, 321). It resolves each specifier against the in-memory set and `sourcePath()`s it. It is synchronous, CPU-bound and has no I/O, because the bytes are in `capturedBytes`.
2. `capturedImports` is filled in two places:
   - `rememberCapturedV1` (line 126-131) after a cold walk, only if the memo is wired (`options.memo`, `options.roots===undefined`, and `!catalogueData||dataAdmitted`, line 314) and `nxAuthorizerMemoDirectoriesV1` succeeded (line 127-128: an early `return` skips `capturedImports.set`).
   - `servedFromMemoV1` (line 162) on a memo hit.
3. The memo (`🧊️memo/🟦️.ts`) is one JSON file per (workspace root, entry, installed, catalogueData): `nxAuthorizerMemoFileV1` (line 63-66), stored under `~/Library/Caches/semio-repo/source-memo/<sha(root)>/<sha(entry...)>.json` (macOS; `nxAuthorizerMemoBaseV1`, line 56). It holds the manifest with per-file sha256, directory dev/ino, absent/directory/package observations, marks, the imports map, and per-file import shapes. The write is atomic (`writeNxAuthorizerMemoV1`, line 159).
4. Invalidation: the whole file is rejected if `memo.root!==resolve(root)`, `memo.entry`, `memo.installed`, or `memo.implementation!==nxAuthorizerMemoImplementationV1()` (lines 116, 128). The implementation key is `sha256(runtimeKeyV1()+ the bytes of 6 files)` (`NX_AUTHORIZER_MEMO_IMPLEMENTATION_FILES_V1`, line 34). It also fails if any directory inode changes (line 109-111), any listing/absence changes (line 119), or any file digest differs. A partial replay (`replayNxAuthorizerMemoPartialV1`, line 126) repairs up to `SourceReadAhead.maximumChangedFiles` changed files when their import shape is unchanged (`🟦️.ts:177-196`).

## Candidate causes (question 2), ranked

| Cause | Verdict |
| --- | --- |
| Cold memo from a tool-image change | The key does not contain the tool image hash. It contains the 6 implementation files plus the runtime key. Any edit to those files (all in `🔏️authorizers`) or a runtime upgrade makes every memo cold. |
| Memo not wired for the runtime-entry capture | Real. `🚪️command/🔌️runtime/🟦️.ts:25` calls `captureCompilerBuildSourceClosureV1(root,entry,original,control)` with no `environment`. At `🏗️compiler/🟦️.ts:18-19`, `environment===undefined` means `memo===undefined`. Neither the capture nor the imports are memoized, so `capturedImports` is empty and the imports are rescanned every run. |
| Serial I/O | No. The projection has no I/O. The memo replay uses `CONCURRENCY=24` (`🧬️schema/🔣️.json:669-673`). |
| Full tree walk without a journal | The cold walk is breadth-first over the import closure only (about 1.4k files per the comment at `🟦️.ts:105`). The tree-wide listing (100k+ "Listing source entries", lines 380-395) belongs to the graph file inventory, not this phase. |
| Contention or the warden | Only at the graph worker start (lines 31-43). Not in this phase. |

## Memo key (question 3)

- It does not include a tool image hash. It does include `resolve(root)` (file path digest at line 64, `memo.root` check at lines 116/128) and directory `dev:ino` (`nxAuthorizerMemoDirectoriesV1`, line 136-148). If the build captures from a per-run source snapshot (the log shows `/Users/ueli/.l/3f08/s/source-bf30dda1/...`), the memo is cold on every new snapshot root, but I could not confirm which root the compiler capture receives from the logs.
- The implementation hash covers the 6 files. A landing that touches them invalidates all memos.
- The per-file shape (`fileShapeV1`, line 135-139) is already content-addressed, but it is stored inside the whole-capture file, so it is useless once any key above changes.

## Ranked fixes by time saved

The phase costs at most about 30 s per run, so no fix below recovers the 34 minutes. Ranked by benefit:

1. Fix the misleading heartbeat (saves most of the diagnosis time, not build time). Print `(done)` when the phase has ended, as `🏡️resident/🚪️client/🛰️plan/🟨️.mjs:53,60` already expects, using `onPhase` in `🏗️build/⏱️profile/🟨️.mjs:61,71`. This is a door change (`🚪️door`) and needs a schema text update for `liveness.texts`.
2. The real cost: dependency binding/adoption (about 30+ min). Owned by another agent. Not touched.
3. Content-addressed per-file memo of `scannedImportRowsV1` results keyed by `sha256(bytes)+installed+extname`, independent of root, inode and implementation files (the scanner's own version goes into the key). It replaces the whole-file memo at `🧊️memo/🟦️.ts`. Saves the whole imports scan (seconds to about 30 s) and survives landings and snapshot roots. It needs a schema change (`MemoPolicy`) and is not a contained edit.
4. Wire `environment` in `🔌️runtime/🟦️.ts:25` so the runtime-entry capture uses the existing memo. Contained, but I could not confirm the root it sees, so benefit unknown.
5. Journal-driven incremental walks: the partial replay already covers the changed-file case. Gains are marginal here.
6. Parallel bounded readers: no I/O in the imports phase. Bounded workers would split the CPU scan, but the scan is short.
7. Persisting the inventory across runs: this is what the memo does; the gaps are items 3 and 4.

## Stage generator

I did not write `source-inventory-imports-stage.py`. No fix in the table is both contained and worth it: the phase is at most about 30 s, item 1 touches the door schema and text in two languages, and item 3 needs a schema change. The generator would be built on a misdiagnosis. Wiring the heartbeat first lets the next run attribute the 34 minutes correctly.

## Heartbeat fix stage (`source-inventory-heartbeat-stage.py`)

Builds stage `🗑️generated/i` with `repo land checkout` plus asserted single-match edits; `python3 -I source-inventory-heartbeat-stage.py --dry` edits in memory and verifies (it passed: 10 files). It does not touch dependency-binding code.

Cause of the missing `(done)`: `profileCurrentPhaseV1` printed `(done)` only when `openPhases===0`, so any enclosing open phase (such as `door.script`) hid it, and nothing printed the open phase or any per-phase time.

Changes:
- `⏱️profile/🟨️.mjs`: `openPhases` becomes a list of `{phase,start,end}` entries, so each phase has its own start and end. `(done)` now means the last-started phase ended. New `profileLiveV1(now)` returns `{phase, tookMilliseconds?, open?:{phase,milliseconds}}`. Types are added in `🟨️.d.mts`.
- `🚪️door/🔣️.json` and `🧬️schema/🔣️.json`: new required `liveness.tookTexts` and `liveness.openTexts`, each with en and de. The existing `texts` are unchanged, so the line prefix stays compatible with the resident regex, the `failureNoise` pattern and the read-watch fixture.
- `🚪️door/🟦️.ts`: new `renderBuildDoorLivenessV1`, which fills placeholders in a single pass, and `BuildDoorLiveV1`. The `phase` option of `startBuildDoorLivenessV1` is replaced by `live`.
- Line format: `[repo] still working after 2043 s; last phase started: source.inventory.imports (done) [took 12 s]; open phase: door.script for 2040 s`. German: `... (done) [dauerte 12 s]; offene Phase: door.script seit 2040 s`.
- Tests: the profile tests update the nested `(done)` expectation and add a live-view test. The door test is adapted to `live`. New language-agnostic fixture and test: `🚪️door/🧪️tests/🔔️heartbeat/{🔣️.json,🟦️.ts}`, checked against SQLite. Two resident `boot-phase` fixture cases show the client still reads `(done)` and `(walked N files)` with the new trailing text.

Desk check (static, plus Python only):
- All 19 `sub()` anchors matched exactly once on the current files.
- Brace/paren/bracket balance deltas of the edited TS and mjs files are zero.
- The Python `sqlite3` module renders every fixture row in both languages with the same SQL the TS test uses. The result equals the fixture text and an independent Python mirror of the renderer, including the placeholder-looking phase `{seconds}` and the rounding of 12.4 s to 12 s and 1.5 s to 2 s.
- The resident regex matches the new lines: `(done)` and `(walked 432 files)` are captured.
- The new docstring emojis (⌛️ 🫀️ 🔔️) do not occur in the edited files.
- No other consumer of the old text exists outside the framework folder. The remaining matches only use the prefix `[repo] still working after N s`.
- Not run: the TypeScript typecheck and bun tests (no processes allowed).

## Stage run (2026-12-05), stopped at PAUSE

Stage `🗑️generated/i` built (10 files dry, 8 paths staged). `repo stage typecheck`: first run SIGKILLed by the memory warden, retry failed with 1 error: `🚪️door/📜️script.ts(11,205): error TS2345: ... Property 'signal' is missing in type '{ root: string; args: readonly string[]; languages: string[]; }'` (call of `runReadOnlyHostStatusV1`; `📜️script.ts` is not staged and its live mtime predates the stage, so this looks like a live red from a peer change in `🔭️status`, not from this stage; not confirmed on the live tree). Test and land not run. No rollback point.

### Stage typecheck error `🚪️door/📜️script.ts(11,205)` (TS2345, `signal` missing)

The error is red on live and not caused by the stage.
- `📜️script.ts` line 11 col 205 is the call `runReadOnlyHostStatusV1({root,args,languages})` from `🏡️resident/⌨️command/🌐️host/🔭️status/🟨️.mjs`.
- The parameter is declared at line 36 of that file as `{root,args,languages,environment=...,platform=...,stdout=...,stderr=...,signal}`. Under allowJs, `signal` has no default and no JSDoc, so TypeScript infers it as a required property. The call omits it.
- The stage touches neither file. Its bases are only the profile files, the door `🟦️.ts`, the door policy, schema and test, and the boot-phase fixture. `📜️script.ts` was last modified Dec 3 13:58 and `🔭️status/🟨️.mjs` Dec 3 11:29, both before the stage was built. `startBuildDoorLivenessV1` and the `profile` types are not referenced by `📜️script.ts` or by that `.mjs`.
- So the stage changed no type reachable from line 11, and `source-inventory-heartbeat-stage.py` needs no edit. A fix belongs in the `.mjs` owner's change: `signal=undefined`, or a JSDoc `@param {{...signal?:AbortSignal}}`.

### Typecheck fix added to stage i

The generator now also edits two files with asserted single-match edits (`--dry` passes, 12 files):
- `🚪️door/📜️script.ts` line 11: the status branch creates an `AbortController` and passes `signal`. It follows the door's only existing cancellation pattern (`🏃️main/🟦️.ts:39-42`). SIGINT aborts and sets exit code 130, SIGTERM aborts and sets 143. The listeners are removed in `finally`, and an abort keeps the signal's exit code instead of the status result. No shared helper exists. The script cannot import the runtime seam without breaking the door's startup budget (see its comment at line 4), so I did not invent a second mechanism.
- `🏡️resident/⌨️command/🌐️host/🔭️status/🟨️.mjs:36`: the docstring gets a JSDoc `@param`/`@returns` that types the options with `signal:AbortSignal` required on purpose.
