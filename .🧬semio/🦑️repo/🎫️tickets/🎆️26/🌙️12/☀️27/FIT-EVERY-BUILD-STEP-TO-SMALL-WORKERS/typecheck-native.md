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
