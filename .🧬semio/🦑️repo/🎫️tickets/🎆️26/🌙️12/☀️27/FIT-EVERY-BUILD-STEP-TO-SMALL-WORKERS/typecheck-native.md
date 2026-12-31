# Type check with the native TypeScript 7.0.2 compiler

## Stages

- `~/.local/share/semio/typecheck-native-stage` (after `common-batch-7-stage`): the switch.
- `~/.local/share/semio/typecheck-shadow-stage` (after the switch): the 5.9.3 comparison after a landing.

## Call for fast-landings (the shadow; `🚉️land` is theirs)

File: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/⌨️command/🟦️.ts`, beside `landShadowStartV1`.

```ts
import {typecheckShadowStartV1} from "../../🔬️typecheck/🪞️shadow/🟦️.ts";
if(result.status==="landed")typecheckShadowStartV1(root,landCacheDirectoryV1(root,environment,policy),result.id,result.entries,environment);
```

Deviations from the request, both to keep `🚉️land` untouched: the shadow measures 7.0.2 itself as well (the landing does not hand over its diagnostics, seconds or peak); it records the changeset paths and digests, and derives the roots as `repo typecheck` does, so an importer that moved without being in the changeset is not detected. It runs on the hub only (no fleet operation runs 5.9.3 yet), at priority 19, with a capacity grant of 9600 MB; line and rows are in `<land cache>/typecheck-shadow/`.

## Values and rules in the switch stage

- `checkers` 1; `maximumRoots` 96 (a project with more files is checked in parts, diagnostics united by file, line, column, code); `heap` 2048..6144 MB as `GOMEMLIMIT`; `firstRunMegabytes`, the `typecheck` need class (highest peak 2775 MB + 15 %) and the fleet operation's `memoryMegabytes`: 3192.
- Learned classes `typecheck-program`, `typecheck-program-small`; edit health sizes and learns from the first. A requester's learned gate peak is keyed `typecheck_<version>`; a declared need beats a worker's learned one.
- Tool `tsc-native` in the registry (locator `provisioned`, partition `node_modules`, no new locator kind); version and SHA-256 are refused by name when they differ.
- Ambient declarations of a project are added to every configuration (every part), uncounted.
- A compiler path ending in `.js`, `.cjs` or `.mjs` starts under the runtime (the frozen-snapshot test uses `.mjs`).

## Ambient declarations of our own below the scan roots and the server

- `📚️library/📦️packages/🟦️typescript/bun-test-matchers.d.ts` (`declare module "bun:test"`): in the whole program of `library` and `workspace` (their `include` covers it), not of `server-build` or `server-next`. Now ambient for those two.
- `🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🕸️wasm-outputs/🧪️tests/🧰️support/whatwg-url.d.ts` (`declare module "whatwg-url"`): its test names it with `/// <reference>`, so a selection loads it; no change.
- `next` (`node_modules`, `server-next`): as before, now in the configuration too.

## Type check run of 2026-12-27 (old base, live tools, so TypeScript 5.9.3)

Run `20261227T041841339Z-30614-6vuhzw`: red, 12 errors, 31 files (17 importers), 114 elsewhere, compile 423 s, overlay build 3396 s. Nine in `green-heal/🧪️tests` (matcher declaration missing in a selection, fixed by the ambient rule), two in the compiler test (fixed), one at `edit-health/🧪️tests/🟦️.ts` 435 (open).

`repo stage typecheck` runs the live `landTypecheckV1`, so it never exercises the staged compiler path; no supported command runs the staged `repo typecheck` in the overlay. `typecheck-native-run.sh` lends `check-b7-stage` to the stage for its run, because an overlay is live plus one stage.

## Rust twins, for the next native binary (changed in source, never compiled)

`🔬️typecheck/⚙️compiler/🦀️.rs` (program path, launch, `--checkers`, `GOMEMLIMIT`), `🏃️local/🦀️.rs` (parts of `maximumRoots`, union of diagnostics), `📊️library/🦀️.rs` and `🧪️tests/🦀️.rs` (program path). Ports renamed so the installed binary is ignored: `SEMIO_NATIVE_TYPECHECK_PROGRAM` with `--compile-repo-typecheck-v2`, `SEMIO_NATIVE_LOCAL_TYPECHECK_V4` with `--run-local-repo-typecheck-v4`. The Rust twin does not check the program's version or SHA-256.

## Open gaps

- Only the darwin-arm64 executable has a pinned SHA-256; the other hosts are pinned by the bun.lock SHA-512 (checked by the installer) and the package version.
- The program is still installed as a transitive dependency of jco. A direct dependency needs a package.json and lock change.
- The two-compiler comparison covered the 312 files that had 7.0.2 errors. An error that only 5.9.3 finds in another file would not show; a whole 5.9.3 run of the current tree was not made.
- The shadow stage: its 4 unit tests pass (run beside the overlay); its script, which drives both compilers, has never run.
- The whole-library report (`📊️library`) is one unsplit run.

## Where the compilers differ (312-root comparison, `oerrs.out` 831 errors, `nerrs.out`)

Same error, other code or column (5.9.3 -> 7.0.2), 23 rows:

- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🪓️memory-safety/🧪️tests/final-tick.test.ts` 17:74 TS2769 -> 18:5 TS2769
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests/🟦️.test.ts` 27:40 TS2345 -> 27:40 TS2740
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧱️grant-timeout/🟦️.ts` 19:101 TS2769 -> 19:149 TS2769
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧪️tests/🧭️selection/anchored.test.ts` 12:310 TS2345 -> 12:309 TS2345
- `🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧪️tests/cold-registry.test.ts` 7:958 TS2345 -> 7:958 TS4104
- `🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts` 89:734 TS2345 -> 89:734 TS2739
- `🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🛟️native-fallback/🟦️.ts` 47:51 TS2345 -> 47:51 TS2741
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts` 354:434 TS2345 -> 354:434 TS2353
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts` 362:434 TS2345 -> 362:434 TS2353
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🎟️lease/🧪️tests/capability.test.ts` 24:66 TS2345 -> 24:66 TS2741
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🧹️maintenance/🔍️eligibility/🧪️tests/🟦️.test.ts` 10:82 TS2345 -> 10:82 TS2741
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/⚖️placement/🗣️standing/🧪️tests/🟦️.ts` 113:138 TS2345 -> 113:138 TS2741
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/⚖️placement/🗣️standing/🧪️tests/🟦️.ts` 118:30 TS2345 -> 118:30 TS2741
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📦️dependency-capacity/🧪️tests/🟦️.test.ts` 10:148 TS2345 -> 10:148 TS2739
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📦️dependency-capacity/🧪️tests/🟦️.test.ts` 13:90 TS2345 -> 13:90 TS2739
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🥚️leaked-births/🧪️tests/🟦️.ts` 35:149 TS2769 -> 35:158 TS2769
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🛎️service-capacity/🟦️.ts` 33:45 TS2345 -> 33:45 TS2741
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🟦️.ts` 306:55 TS2345 -> 306:55 TS2739
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🎭️stage-overlays/🟦️.ts` 39:95 TS2769 -> 39:104 TS2769
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🛡️tool-pins/🟦️.ts` 102:36 TS2345 -> 102:36 TS2741
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/🔄️stale-daemon.test.ts` 16:39 TS2345 -> 16:39 TS2741
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/🔄️stale-daemon.test.ts` 20:43 TS2345 -> 20:43 TS2741
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/🔄️stale-daemon.test.ts` 24:43 TS2345 -> 24:43 TS2741

Rows only 7.0.2 reports, 19:

- `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🪓️memory-safety/🧪️tests/final-tick.test.ts` 18:19 TS2769: further column of a statement that 5.9.3 reports on the same or the line before
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 235:31 TS2307: live edit between the two runs
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 246:12 TS18046: live edit between the two runs
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 246:79 TS18046: live edit between the two runs
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 248:41 TS18046: live edit between the two runs
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 248:74 TS18046: live edit between the two runs
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 250:7 TS18046: live edit between the two runs
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 255:115 TS18046: live edit between the two runs
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 255:125 TS18046: live edit between the two runs
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 255:142 TS18046: live edit between the two runs
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 255:184 TS18046: live edit between the two runs
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 256:37 TS18046: live edit between the two runs
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 257:27 TS18046: live edit between the two runs
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` 258:5 TS18046: live edit between the two runs
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️green-heal/🔌️real/🟦️.ts` 38:2 TS2739: new red of 7.0.2, fixed in the switch stage
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️green-heal/🔌️real/🟦️.ts` 39:3 TS2769: new red of 7.0.2, fixed in the switch stage
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🥚️leaked-births/🧪️tests/🟦️.ts` 35:169 TS2769: further column of a statement that 5.9.3 reports on the same or the line before
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🎭️stage-overlays/🟦️.ts` 39:116 TS2769: further column of a statement that 5.9.3 reports on the same or the line before
- `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts` 1:31 TS2724: live edit between the two runs

Rows only 5.9.3 reports, 1:

- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🚪️client/🧭️native-fallback/🟦️.test.ts` 30:176 TS2322: 7.0.2 is laxer, accepted

Some messages also list the members of a union in another order (measured by the coordinator over the split runs).

## Sample over all areas (condition for the landing, set by the main session on 27 December)

- 520 files that were not among the 312 compared ones, chosen at random (seed 20261227) per area: library code 80 of 3,778, library tests 80 of 2,420, library tests with fixtures 100 of 3,810, UI (`.tsx`) 80 of 1,438, plugins (`✏️s`) 80 of 12,094, rest of the framework 60 of 8,482, hub and sites 40 of 1,412. Each with the configuration `repo typecheck` would use (library or root project) plus the ambient matchers.
- Both compilers check the same files and everything they import. Scripts: `typecheck-sample.py`, `typecheck-sample.sh`.
- Reading it: no missed error among 80 files means at most about 3.7 percent of that area can be affected (95 percent certainty), among 100 files about 3 percent, among 40 about 7 percent.
- An error only 5.9.3 reports is listed, and its class is searched in all files: the class counts, not the single case.

## For the next dependency change

`@typescript/typescript-<platform>` 7.0.2 is installed only as a dependency of `@bytecodealliance/jco`. Declare it ourselves in `package.json` and the lock file. Until then another version is refused by the pin in the tool registry, never used.

## Changed defaults of TypeScript 6.0 and 7.0 (release announcements on devblogs.microsoft.com)

| Default | Effect here |
|---|---|
| `types` is `[]` | Set in the generated configuration when the chain names none: the folders of `node_modules/@types`, listed by name. Not `["*"]`, which 5.9.3 (the reference and the oracle) does not know. |
| `noUncheckedSideEffectImports` true | Set to `false` when the chain names none. |
| `strict`, `target`, `module`, `moduleResolution`, `esModuleInterop` | The root `tsconfig.json`, which every project chain extends, sets each. |
| `rootDir` is `./` | Only shapes emit; every configuration has `noEmit`. |
| `libReplacement` false | No `@typescript/lib-*` package is installed. |
| `stableTypeOrdering` | Only the order of union members in messages. |
| Removed options (`baseUrl`, `downlevelIteration`, old `module` and `moduleResolution` values) | None is set by the root `tsconfig.json`; the whole-program runs reported no option error. |

Other checking changes of 6.0 (generic calls with function expressions, `this`-less functions, merged DOM libraries) are what the whole-program comparison measures.

## Triage of the 17 red tests of the 07:21 run

Ours, fixed in the stage, not rerun: verdict fixture column (35, was 29); split test (the shared file is unchecked without `--all-errors`); AMBIENT LAW programs (suffix match missed a file inside the checkout); warden pattern (two tests: a pattern not starting with `^` is read as a source fragment).

Expectation stale through our change, fixed, not rerun: build-info test (7.0.2 exits 1, not 2, and prints `Check time: 0.000s` when warm); two generator tests (their fake compiler sat at the 5.9.3 path, so the command started `repo dependencies ensure` in their temporary folder); edit health capacity vectors (4608 to 2560).

Red without us, by reading only (the script now runs them on `check-b7-stage` to prove it): declaration drift (`📥️source/🔏️closure/🟢️node`, arity 4 and 6); need placement (its cases and the `test-file` class are unchanged); lease load report (`test-file` class); two remote-operation tests (`/pins/lock/file is not allowed`, missing `ProgressFixture`); tool registry (the `prettier` pin points at nothing in `package.json`); resolve (`sealed is not defined`); edit health retained admission (least certain of these).

## UI memory: what makes a few roots large (static import graph, not measured)

`ui/graph.py` in the scratch folder follows import, export, `import()`, `require` and reference edges; it gives 8866 files for UI part 0 (measured 8329) and 4533 for part 1 (measured 4293).

One root, `✏️s/🧑‍💻dev/📖️stories/🎭️shell/🧪️.story.tsx`, loads 7954 files, 3192 of them build tooling (repo library and process module). Two edges cause it:

- `📇️registry/📖️catalog-view/🟦️.ts` imports two functions from the barrel `📚️library/📦️packages/🟦️typescript/📇️inventory`, not from their source `📚️library/🕸️dependencies/🧩️runtime`.
- `📇️registry/🎮️playground/📋️contract/🟦️.ts` takes a type from `📦️packages/🟦️typescript/🎮️playground`, not from `🎮️playground/🖥️native-host`.

With both redirected (`~/.local/share/semio/ui-closure-stage`): part 0 5467 files, the 81 roots 7018 instead of 10417, the shell story 4211. No split by closure and no larger booking would then be needed; the memory figure is still to be measured (`ui/measure.sh`).

Also: `b7-2-source-stage` has 6 outdated bases of its own (the 25 counted earlier are mostly covered by stages below it).

## Result of the sample over all areas (runs of 27 December 07:57 to 10:16, evaluated 28 December 20:20)

520 files in ten runs, both compilers over the same files and all they import. Compared by file and line.

| Area | 5.9.3: errors, peak, seconds | 7.0.2: errors, peak, seconds |
| --- | --- | --- |
| library code (l / w) | 80 / 70, 7,443 / 6,447 MB, 110 / 115 s | 82 / 72, 2,539 / 2,059 MB, 25 / 34 s |
| library tests (l / w) | 73 / 70, 6,687 / 6,658 MB, 148 / 112 s | 75 / 75, 2,148 / 2,034 MB, 34 / 41 s |
| library tests with fixtures (l / w) | 77 / 76, 7,969 / 6,572 MB, 145 / 110 s | 79 / 78, 2,497 / 2,253 MB, 32 / 17 s |
| rest of the framework | 89, 10,045 MB, 160 s | 92, 3,251 MB, 35 s |
| plugins | 105, 9,830 MB, 193 s | 107, 2,930 MB, 38 s |
| hub and sites | 141, 8,081 MB, 138 s | 143, 2,591 MB, 33 s |
| UI (`.tsx`) | 376, 13,054 MB, 266 s | 381, 4,088 MB, 59 s |

- **Only 5.9.3 reports: 3 lines,** all "Cannot find module" for a file that exists now (`browser-host` 34, `flight.tsx` 10, `emitter/contract` 66). Inferred: the file arrived between the two runs. No real error of the sample is missed by 7.0.2.
- **Only 7.0.2 reports: 10 lines.** Three are the same kind of arrival (`bootstrap` 130, 131, 136). Two are `green-heal/🔌️real` 38 and 39, repaired in the switch stage. Five are repaired by `strict-types-stage` (cad `action-execution` 524, `line-visibility` 407, `host-io` 521, `AgentBridge` twice).
- Above 3 GB with 7.0.2: UI (4,088 MB) and the rest of the framework (3,251 MB) in ONE run. The switch checks at most 96 files per part; for UI `ui-closure-stage` removes about half of the loaded files (not measured).
- Peak is the physical footprint of `time -l`; one run each.

## State, 28 December 20:20

Rebased onto live (four files, one of them generated anew from the merged catalogue; live's compact catalogue lacked the flag `--compiler-placement`). `after` is empty, since `b7-2-source` is live. Land `strict-types-stage` before it. Tests: not run yet on this base.
- 29 December, 03:48: the proof over the three differing files is NOT there yet. The run ended with "VALID", but 5.9.3 had listed no file at all (0 files, 77 s, 2,378 MB): it broke off, and the script had dropped its exit code. The script refuses such a run now; queued again.
- 29 December, 05:44 to 05:49: the proof over the three files is there. Both compilers ended by themselves, 6,823 files read, none changed meanwhile: NO error in the three files in either version, and no line that only 5.9.3 reports. Both report the import made to miss. Still open: 7.0.2 reports 120 errors against 35, among them `bun:ffi` and `bun:jsc` "cannot find module", which 5.9.3 resolves; that must be explained before the switch.
- 29 December, 07:25: `repo stage test` of the 18 files ran at last (1,823 s, on the hub): 10 green, 8 red (typecheck, frozen snapshot, need-and-wait, need-placement, lease, tool registry, tool resolve, edit-health). The bases of the stage have moved since; rebase first, then judge the reds against live. Not handed over.

## 30 December

### Rebase (measured)

- Copy of the stage from before: `~/.local/share/semio/typecheck-native-stage.before-rebase-2026-12-30`.
- 11 of 46 bases had moved. 8 merged without conflict (`stage-rebase.py`); `🔬️typecheck/🟦️.ts` (live: importer levels, `unjudged`) and `checkout-test/🔌️client/🟦️.ts` (live: silent workers, `start-code`) merged by hand, keeping both sides: `new Set(unrefreshed)` plus `unjudged`, and `checkoutTestGateNeedV1` on live's avoid set.
- The frozen catalogue `⚙️operations/🗜️runtime/🔣️.json` is generated from the merged catalogue; the repo's own `catalogueRuntimeFromTextV1` gives the same bytes.
- Proof: live-to-stage changes the same lines (JSON: the same values) as base-to-stage did. Differences: the three lines both sides changed, and the catalogue flag `--compiler-placement`, which live now has.
- No live file outside the stage reads the renamed `compiler.script` of the typecheck policy.

### 120 errors against 35 (explained, measured)

- The proof script did not use the configuration the stage generates. `typecheck-three-files-options.json` had no `types` key; 7.0.2 then loads no type package (default `[]`), 5.9.3 loads all of `typeRoots`.
- One file that imports `bun:ffi` and `bun:jsc` and uses `Bun` (`🗑️generated/bunffi`): with the proof's options 7.0.2 reports TS2307 twice and TS2868, 5.9.3 nothing. With what `typecheckConfigurationV1` writes, for the fallback project (81 types listed) and for `library` (`types: ["bun","node"]` from its own chain), both report nothing. Peaks 39 to 156 MB against 300 to 387 MB.
- The stage's configuration is not the cause; nothing in it was changed for this.
- The guard `a project without its own types and side-effect rule is judged ...` now imports `bun:ffi` and `bun:jsc` too. Green; red with `typecheckDefaultsV1` emptied in a throwaway mirror.
- The options file now holds the generated `types` and `noUncheckedSideEffectImports`.

### `strict-types-stage` and `ui-closure-stage`

- `strict-types-stage`: landed (3 files identical on live, the fourth holds the stage's line and moved on since). Obsolete; no longer a condition for the switch.
- `ui-closure-stage`: not live, both bases still current. Not needed for the verdict; it lowers UI memory (file counts above, memory not measured).

### The eight tests red on 29 December, stage and live (`typecheck-native-reds.sh`, one file after the other, `bounded.py` 1024 MB, measured 30 December)

| File | Stage | Live | Judgement |
| --- | --- | --- | --- |
| need placement | 0 | 0 | green now |
| need-and-wait | 1 | 1 | same failure: `a gate that ran asks the next time for ...`, the fake ship answers without a staged-text digest |
| lease | 0 | 0 | green now |
| tool registry | 1 | 1 | same failure: a pin source points at nothing |
| tool resolve | 1 | 1 | same failure: `execution preserves prefix, caller arguments and suffix` |
| edit health | 1 | 1 | same failure: `Edit health capacity admission failed` |
| frozen snapshot | 0 | 1 | stage green; live ran into the 120 s test limit (inferred: load) |
| typecheck, 2 tests of 29 December only (`-t`) | 1 | 1 | `native dry-run vectors` green; `DECLARATION DRIFT LAW` red with the same three lines (closure arity, two undeclared in `owner-scope`) |

None is red because of the stage, so none was changed.

### Same verdict on the same files (`typecheck-native-verdict.ts`: live's run with 5.9.3 against the stage's run with 7.0.2, importers off)

| Selection | 5.9.3 | 7.0.2 | |
| --- | --- | --- | --- |
| green: `⚙️operations/🗜️runtime/🟦️.ts`, `⏯️steps/🟦️.ts` | passed, 0 errors | passed, 0 errors | same |
| red: the two and a file with seven faults | failed, 7 (TS2307 1:23, TS2322 2:14, TS2741 3:14, TS7006 4:21, TS2339 5:40, TS1294 6:13, TS2322 8:14) | the same 7, same lines, columns and codes | same |
| `resident/🧪️tests/🚪️client/🧭️native-fallback/🟦️.test.ts` | failed, 4 TS2322 (30:143, 30:176, 30:193, 30:223) | failed, 3 (30:176 missing) | **differs** |

Peak 350 MB for the whole comparison; 5.9.3 7 to 11 s per selection, 7.0.2 about 1 s.

### The one place where 7.0.2 accepts what 5.9.3 refuses (reduced and measured, `🗑️generated/lenient`)

`spawn?:(o)=>(r)=>X|undefined` given `()=>()=>{}`: 5.9.3 infers `void` for the inner arrow and reports TS2322; 7.0.2 lets the contextual type reach it, infers `undefined`, and accepts. The program is type-correct (the value is `undefined`). Both still refuse a declared `():void=>{}` and a given `()=>void` value. No option restores the old inference (inferred from the announced 6.0 change for `this`-less functions, not searched in the compiler). The verdict of the file stays red (three other errors); a file with only this pattern would pass. **This is for the main session to accept or refuse before the landing.**

### Later on 30 December (decisions of the main session)

- Difference of `()=>()=>{}`: ACCEPTED. Written into the docstring of `typecheckCompileV1` (English and German) and pinned by the compiler test `an unannotated empty inner arrow passes 7.0.2 where 5.9.3 reports it, a declared void passes neither` (both compilers).
- Taken from g1-m08's unsent work on this check: each stream is collected as bytes and decoded once (a chunk border inside a character damaged emoji paths), the bound of the combined output (16,777,088 bytes, `compiler.output-limit`), and its compiler-output test. Added: a test with more than 200 KB of diagnostics whose fake compiler pauses inside characters; red with chunk-wise decoding, green now. Not taken: m08's tree termination (it needs `detached`, so a kill of the check's process group would no longer reach the compiler, and the native compiler starts no children), the fixed minimum of 5,204 MB, `compiler-memory`, the older importer code.
- `🚉️land` `gates.sideBySide.megabytes.typecheck` 10240 -> 3192, held to `capacity.firstRunMegabytes` by a capacity test; the side-by-side test now computes its sentence from the policy.
- `landTypecheckV1` of the stage (its `landTypecheckLiveV1` entry, same function without the importer search) started `@typescript/typescript-darwin-arm64/lib/tsc` and passed (`typecheck-native-gate.ts`, under an outer grant of 1024 MB). The booking of 3192 MB shows in the wait line of an earlier run of the same script (`need 3192 MB ... exec`). `repo stage typecheck` uses it only once the stage has landed.
- Not in the stage: parts that follow the free room (two files with their closure already need 1,555 MB and more, measured by the main session) and a tighter `GOMEMLIMIT` for a small grant (the gate grants the whole booking or nothing): second stage.
- A mistake of mine at 07:17: a wrapper passed empty filters to `bun test`, which then started the whole test tree of a mirror; `bounded.py` ended it at 1,300 MB after a few seconds (inferred from the log times).

## The split (30 December): A `typecheck-7-typescript-stage`, B to follow

Design note for A. The sync service hashes every file its code imports (`🛡️resilience/🧱️attestation-support`, about 4,170 files), among them `🔬️typecheck/🟦️.ts`, its compiler, capacity, heap and JSON files; the installed `repo` embeds the typecheck JSON. A therefore changes none of them: `🔬️typecheck/🔷️native-program/` is a compile port of `runTypecheckV1` with its own policy and texts, used by `🚉️land/🔬️gates` and `🔬️typecheck/⌨️command/🟦️.ts`. It doubles the booking code of `🛂️capacity`. **Part B removes this module again** when the switch moves into the typecheck module itself. Measured with `typecheck-7-split.ts`: built into `repo`: no file of A; in the sync digest: none.

- Direct `repo typecheck`: `--dry-run` and `--declarations` are answered by the installed program as before; a run with paths goes to the script, which by default asks a fleet worker and with `--local` (or without a worker) checks here with 7.0.2. It no longer calls the installed program's typecheck.
- Only darwin-arm64 has a pinned SHA-256; Linux and Windows are pinned by version and the lock file's package digest.
- Warden: a child it does not know counts in the booked run's process tree and is not recognised as a compiler (read from policy and docstrings, not traced).
- `green-heal/🔌️real` lines 38 and 39 are reported by 7.0.2 only. The land gate's live baseline excuses them; `repo stage typecheck` has no baseline and prints them whenever its importer search reaches that file (it imports 4,078 files, and the search is capped at 400 importers).
- Warden match loads none of the files A changes (191 files), so it needs no new run; early stop loads `🔬️gates` and is in the list.
- Open: a real check through A's own path with its own 3,192 MB booking (waited more than 4 minutes; the gate offered at most about 1 GB).

### State at 11:10 (30 December)

- A (`typecheck-7-typescript-stage`): real overlay, 29 test files 354 pass 2 fail (both edit-health, not A's files); whole typecheck file 48 pass 2 fail (`DECLARATION DRIFT`, same three lines on live; `SMOKE ... real machine queue`, timed out waiting for 8448 MB of the unchanged live 5.9.3 path, not run on live). `typescript-memory` "real owned child is observed": live 1/0, A 1/0.
- `stage-typecheck-knows-the-baseline-stage`: baseline typecheck tests 20/0, stage-run tests 12/0 (linked mirror, bounded); sync digest 0, native inputs 0. `green-heal-return-type-stage`: held (sync digest), type not checked today.
- Booking follows the size: NOTHING measured today. The gate granted no memory from 10:49 on (7.6 GB available, floor 4096 MB, spare -996 MB, swap 36 GB, guard critical); even the one-file case did not start. `typecheck-7-measure.py <MB> <label>:<GOMEMLIMIT>:<flags>:<small|gates|two|n10|n40>...` is ready. Older measurements (27 December, old tree): highest 96-root part 2775 MB; 23 roots 2.05 GB; same program 1 checker 2053 MB, 4 checkers 2404 MB; warm build information 1241 MB against 2290 cold; main session, today: two files with imports more than 1555 MB at GOMEMLIMIT 950 MiB.

## Booking follows the size (`typecheck-booking-follows-the-size-stage`, on live's part A)

- Measured by the main session (GOMEMLIMIT 700 MiB, `--checkers 1`), loaded files -> peak MB: 269 -> 82, 348 -> 125, 369 -> 139, 435 -> 210, 438 -> 209; `sweep` (about 4,300 loaded) passed 868 MB and was ended. The compiler loads the walked source files plus 268 (library project, `types` bun and node).
- Rule (`typecheckNativeNeedV1`): inside the range, the steepest measured slope raised over every point, plus 25 % and 256 MB for what runs beside the compiler, never below the module's 1024 MB; the range therefore books 1024 MB. Past 438 loaded files, or for other `types`: 3192 MB. A run that held more raises its class; one ended for memory is repeated once with at least 3192 MB (or 1.5 times), then refused as `capacity.ended`, never reported as a type error. `GOMEMLIMIT` is the grant less 256 MB. One part up to 96 roots, as before.
- The walk is `importClosureOfFileV1` and stops at the range (under 1 s inside it); it counts one file more than the compiler on three measured roots, so 438 measured reads as 439 (books 3192).
- 256 MB beside the compiler is a reserve: the walk measured 64 MB resident.
- Tests 10/0 (linked mirror, bounded 768 MB, peak 423 MB), Python oracle for the rule. Sync digest 0 of 7, native inputs 0, `stage-reach.py` clean. No type check of the stage itself, no land-gate or command tests (they inject the compiler), nothing measured by me.
- Roots that would widen the range (by walk, loaded): `🛰️sidecar/🕸️graph/🔬️stall` about 849, `📏️incremental/🏎️bench/🛰️fleet/🏃️runner` about 1339. Between about 1,400 and 2,800 loaded no root exists in library and process.

Split into changed files first, importers second (not built): worth it only when the changed files alone are inside the range and the whole check is not (of the counted stages: warden-uncovered, half of the cost is then one extra run of seconds and 1024 MB). Where the changed files already load about 4,300 (most stages), the early run costs as much as the full one.

## `small-grant-names-both-figures-stage` (3 files, `93f5cdcc486817fa`, after the booking stage, which is live)

Inside an outer booking that holds less than the check expects, `withNativeCapacityV1` writes one line with both figures (en / de) and runs within it; ended for memory there, it is refused as `capacity.ended-within` with both figures and not repeated. Red first on the unchanged module (11 pass, 2 fail), then 13/0 (linked mirror, 768 MB). Sync 0, native 0, reach clean. `small-grant-CHECK-ONLY-stage` was only for the test run.

## Blocker g1-m18-1322 (read, no code)

The guess (the outer grant dropped at `🌡️host-capacity/🟦️.ts:176-177`) does not fit this command.
- Those lines do drop the inherited grant when `retainReservation` is asked and the outer one is smaller, but only `withRootCommandCapacityV1` and `withLazyRootCommandCapacityV1` call them (`🟦️.ts:696`, `:744`); `repo capacity run` does not.
- `capacity run` under an inherited grant: the native route declines (`⌨️command/🏃️run/supervisor.rs:113`), its worker borrows the parent grant (`🏃️run/🦀️.rs:418-421`), and the TypeScript route gets the inherited grant at once and refuses `exactGrantRequired` when it is too small (`⌨️command/🟦️.ts`, `run`). Neither queues a second 768 MB on top.
- Without an inherited grant, every `capacity run --memory=768` books twice in a row: the input fingerprint (at most 512 MB, `🏃️run/fingerprint.rs:29-64`), released when `observe` returns, then the run itself (`schedule.rs:33`). Own logs show exactly "512 MB reserved" followed by the requested figure.
- Inferred: the 512 MB line was the fingerprint and the 768 MB simply waited for memory; the run record lies on g1-m18 and was not read. Smallest cure, if the reading is right: let the admission lines name their step (fingerprint or run), so two bookings do not read as one held beside another.

## `small-booking-knows-the-real-configurations-stage` (5 files, `3b6ed9cf72453d81`)

The command picks its configuration from the policy's projects only (`typecheckProjectOfV1`): library, server-next, server-build, else `workspace` = the root `tsconfig.json`, which names no `types`, so every installed type package is loaded. The booking knew only `bun, node`.

Measured (GOMEMLIMIT 700 MiB, `--checkers 1`, the configuration the command writes; counted = walk of checkout files + base), source files walked -> compiler "Files:" -> peak MB:
- root: 1 -> 645 -> 149; 15 -> 708 -> 161; 421 -> 1306 -> 385. Base 644 (90 lib, 422 `@types`, 132 packages they pull).
- server next: 1 -> 273 -> 93; 9 -> 538 -> 116 (base 272).
- server build is `bun, node`: the library row (271 walked -> 274 -> 98).
The walk does not count files of other packages a selection imports (the points include them). The root base is bound to the digest of the sorted folder names of `node_modules/@types` (not counted: the packages those folders pull would need module resolution the closure walk does not do); another list keeps 3192 MB and turns the new test red.
Tests 14/0 (linked mirror, 768 MB); the new one red on live (13/1). Sync 0, native 0, reach clean.

## State at the hold (hub memory critical): 2, 3 and 4 as text

Nothing below is proven; nothing runs.

**2, steps up to about 1,250 loaded files.** Library set: no point above 761 yet; a real set exists, the files of `refusal-names-its-cause-stage` (walk 896, counted 1164; configuration in `🗑️generated/sets/library-refusal`). Root set reaches 1,065; for about 1,250 a selection with a walk near 600 is still to be found. No library selection near 1,000 or 1,500 found (the others walk 512 or about 4,400): leave those out. Commands after the hold: `sh <T>/typecheck-7-middle.sh library-refusal` (twice, waits for 2000 MB free swap), then add `[1164, <peak>]` to the points of the first set in `🔷️native-program/🔣️.json`, extend `booking.json`, new stage on live's text.

**3, `typecheck-stage-changed-files-only-stage`** (6 files). `repo stage typecheck <stage> --changed-only`: first line "changed files only, N importers NOT checked" (en/de, "at least" at the search limit), JSON status `half` with `unchecked`, exit status 6 (command uses 0-5 and 130; capacity run 75, 125, 143; time limit 124), errors 1; runs `landTypecheckLiveV1` (no importers); nothing of it is a receipt the gate reads. Not in the usage text: `📖️texts/🔣️.json` of stage-run is built into the native program. First run: 1 of 5 tests passed; three mistakes of the tests corrected since (timing field, `undefined` taking the default, importer case outside the scan roots), NOT rerun. Commands after the hold: `sh <scratch>/run-half.sh two all` (own tests and the stage-run tests), `stage-applies.py`, `stage-reach.py`, `sync-digest.ts`, `native-inputs.py`, then the proof with `need/real.ts`. Overlaps `stage-typecheck-knows-the-baseline-stage` and `stage-typecheck-on-workers-stage` in `🎭️stage-run/🟦️.ts`; the first already MOVED: whichever lands second is redone on live's text.

**4, `typecheck-stage-importers-together-stage`** (4 new files, after 3): only the core (which files one run checks, which stages an error belongs to, known errors counted, importers beyond the limit named) with table and Python reader, never run. Open: the command (`repo stage typecheck --together <stage>...`), the importer search per stage (`typecheckImportersV1` with its limit lifted), the overlay for stages not yet landed (`stageBatchInputsV1` only composes a closed lock family, so several unrelated stages need their own overlay step), the run of the compiler and the list of errors without the stages (`landTypecheckBaseline`), and the one job on the large machine.

## `typecheck-books-the-middle-stage` (2 files, `17726d68943b52df`)

Point added to the library set: 1,167 counted files (the files of `refusal-names-its-cause-stage` as they lie on live; compiler "Files:" 1,164), peak 632 MB (621, 632, earlier 619), so 762 to 1,167 counted books 918 MB instead of 3,192. The union with the packs files (1,578 counted) needed more than 768 MB (ended at 773 and 779) and is left out. Tests 14/0 (red with the old points). Real path: live `runTypecheckV1` with the stage's module on those 5 files, grant and plan deleted: "admitted exec 918 MB", passed, 4.1 s. Fragile: the set drifted from 896 to 899 walked files within the day; a real set past 1,167 books 3,192 again.

## `typecheck-learns-per-step-stage`

Cause: one learned class for every size; the reservation takes the largest stored peak (no decay), so my 654 MB sample (real-path proof, 15:40:26, hub store) raised every ranged check to 818 MB. Now the class is `typecheck-loaded-ranged:<set>:<step>`; the old name is read by nothing and `estimates.json` is left alone. Tests 17/0 (red before: no class function). Real path with a capacity directory of its own: middle run booked 918, then a small one 512; one class written, `...:library:1167` [601].
