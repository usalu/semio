# g1-m06's unsent landing tool: 36 texts, joined (31 December 2026)

D = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land`. Source: `~/.local/share/semio/own-texts-secured/g1-m06`. Nothing landed, nothing run to a result.

Base of the join: `HEAD`. For every D file of the 36 that exists, live equalled `HEAD`, so `git merge-file` over live gives g1-m06's text; no line newer on live is taken away. The only newer text in the same files is pending, not live (the gate's `⌨️command/🟦️.ts`, and the stages named below).

## Groups

| Group | Cures | Files (below D) | Whole | State |
|---|---|---|---|---|
| Image (4) | `repo land change` answers before copying the tool | `🧊️image/{🔣️.json,🟦️.ts,🧪️tests/🟦️.ts,🧬️schema/🔣️.json}` | yes | `a-change-command-answers-at-once-stage`, **landed** (live = its tree, seen 16:59) |
| Native search (4 + 4) | each step told, cancellable, each folder and manifest once | `⌨️command/🟦️.ts`, `🧬️native/{🟦️.ts,📖️texts}`, `🧪️tests/🧬️native/{🟦️.ts,manifest-cache.*,startup.*}` | yes | `a-landing-tells-its-native-search-stage` + `m06-land-native-tests-stage` |
| Live gaps (4) | a passing check reports "not run", because `textV1` refuses the unused `{count}` | `🩺️live-gaps/🟦️.ts`, `🧪️tests/🩺️live-gaps/{🟦️.ts,🔣️.json,🐍️.py}` | yes | `m06-land-live-gaps-stage` |
| Workspace check (3) | metadata runs through `repo cargo`, offline and locked, without the parent's `SEMIO_BUILD_MODE` | `🔣️.json`, `🔬️gates/🦀️workspace/🟦️.ts`, `🧪️tests/🗂️workspace-check/🟦️.ts` | yes | `m06-land-workspace-check-stage` |
| Stage pool (3) | failed holder publication releases the lock and removes the temporary file | `🎭️stage-run/🎰️pool/{🟦️.ts,🧪️tests/holder-publication.*}` | yes | `m06-land-stage-pool-stage` |
| Lock heartbeat (5) | `stage lock` keeps reporting while Cargo runs | `🎭️stage-run/{🔒️lock/🟦️.ts,🧬️schema,📖️texts,🔒️lock/🧪️tests/heartbeat.*}` | yes | `m06-land-lock-heartbeat-stage` |
| Claims (7) | advisory claim read and hold bounded by a deadline, cancellable, told | `🛎️claims/{🟦️.ts,🧪️tests/{🟦️.ts,hold-discovery.*,🔣️warning-deadline.json}}`, `📖️texts/🔣️.json`, `🧭️flow/🟦️.ts` | **no** | no stage |
| Mirror transition (2) | a former stage root may become sparse | `🎭️stage-run/🧪️tests/mirror-transition.*` | **no** | no stage |

### What the two incomplete groups miss (not on live)

Claims:
- `📁️filesystem/🏷️file-claims/🟦️.ts`: `readClaimEventsAsyncV1` options `sinceMs` and `strict`; `claimFilesV1` world option `initialEvents`.
- `🏗️build/🏷️claims/🟦️.ts`: a third argument of `claimStoreV1` (the directory resolver); export `claimWarningLinesFromEventsV1`.
- No stage that touches these two files has `initialEvents` or `claimWarningLinesFromEventsV1`; no other secured folder holds a claims file outside D.
- `📖️texts` and `🧭️flow` stay with the group: the flow passes `holdUnavailable` and a signal that live's claim port does not take.

Mirror transition:
- `stageMirroredTopsV1` from `🎭️stage-run/🟦️.ts`. It is in no live file of D, no stage tree of that file and no other secured text; only g1-m06's test names it. From the test: `(overlay roots, rust roots, real folders, staged paths)` returns the mirrored top folders without those that only an earlier stage held (live adds `held.staged` to `tops`). Not invented here.

## Stages

Checksums from `stage-sum.py`. All have `deletes []` and `ownTextsReason`.

| Stage | Files | Sum | Reach |
|---|---|---|---|
| `m06-land-live-gaps-stage` | 4 | `8aad721d851828e88a9da5356f3504e2bb2b17b29af8ef989aae98b039235e52` | clean |
| `m06-land-workspace-check-stage` | 3 | `5784b746a9b3bc48310ae1eca61bcae727d44ceef09970433c8e8ab0a0fad8ae` | STOP: native (`🔣️.json`) |
| `m06-land-stage-pool-stage` | 3 | `9b428b00ef5e5f99f6e5524c453cde533319fddd042bfc014ba15a3d4e608277` | clean |
| `m06-land-lock-heartbeat-stage` | 5 | `dfc3e214a4373d8b940b5b281fa2d3b6abd6f5271e1fe5e3da609bfff9fb1e47` | STOP: native (texts, schema); two landing steps: texts and schema first, then `🔒️lock/🟦️.ts` |
| `m06-land-native-tests-stage` (after `a-landing-tells-its-native-search-stage`) | 4 | `9544ebbfb45f65599ac2662d6dcf46a82fd47b3c0ec54b24d6ee2712e2d24a29` | clean |

`m06-land-native-tests-joint-CHECK-ONLY-stage` (74 files, never land) carries the gate chain for its two test files.

## Lines left out

One file only: `🧪️tests/🩺️live-gaps/🔣️.json`. g1-m06 re-indented the whole file (145 of its lines are not byte-equal in the result). The stage keeps live's layout and adds the one new key `progress`; parsed, the result equals g1-m06's file. This also lets the other session's added key `stop` merge without conflict. Every other file of the five stages has every own line.

## The two stages of the other session

`the-live-gap-check-can-be-stopped-stage`: **completes**; does not repeat or contradict.
- `🩺️live-gaps/🟦️.ts`: it changes the index build in `landImportGapsV1`; g1-m06 changes the `passed` notice in `landLiveGapsV1`. Merges clean. It does not cure the `passed` fault.
- `🧪️tests/🩺️live-gaps/🔣️.json`: merges clean, valid.
- `🧪️tests/🩺️live-gaps/🟦️.ts`: **one conflict**, both append a test at the end of the file; keep both blocks.

`a-patch-stage-is-checked-by-land-check-stage`: **unrelated** to g1-m06's work (neither contradicts, repeats nor completes).
- `⌨️command/🟦️.ts`: **one conflict** with `a-landing-tells-its-native-search-stage`. The native stage moves `sayNativeV1(...)` inside the `try`; the patch stage adds `const patched=...` right below the old line. By meaning: drop the old line, keep `const patched=...` before `const stop=cancelling();`. A patch folder then gets only the two scan notices.

## Other pending stages on the same files

- `stage-lock-completes-by-cargo-stage` against the heartbeat stage: **contradiction** in `🎭️stage-run/🧬️schema/🔣️.json`: both add `Lock.const.heartbeatMilliseconds`, g1-m06 `30000`, the other `5000` (one conflict). `🔒️lock/🟦️.ts` and texts merge clean, but there the other stage has its own heartbeat for the plain form, so g1-m06's wrapper would then serve only `--stale`.
- `typecheck-native-stage` (`🔣️.json`) and `pool-asks-for-mounts-stage` (`🎰️pool/🟦️.ts`): merge clean.

## Tests queued (no result awaited)

live gaps `🧪️tests/🩺️live-gaps/🟦️.ts`; workspace `🧪️tests/🗂️workspace-check/🟦️.ts`; pool `holder-publication.test.ts` and `🎰️pool/🧪️tests/🟦️.ts`; heartbeat `heartbeat.test.ts` and `🔒️lock/🧪️tests/🟦️.ts`; native `manifest-cache.test.ts` and `startup.test.ts` (joint stage). No typecheck was run. The Python oracle `🧪️tests/🩺️live-gaps/🐍️.py` was not run by itself.

## Open questions to the author (g1-m06)

1. Do you still hold the file-claims and `🏷️claims` halves outside `🚉️land`? Without them the claims work cannot compile.
2. Where is `stageMirroredTopsV1`? Was your `🎭️stage-run/🟦️.ts` overwritten by a newer replicated text?
3. Lock heartbeat: 30 s as yours, or 5 s as in the Cargo completion stage; one key or two?
4. `hold-discovery.test.ts` and `mirror-transition.test.ts` write into the generated folder of the ticket `SOURCING-END-TO-END`; they should use `SEMIO_TEST_ARTIFACT_DIR` as your pool test does.
5. The secured folder also holds three texts outside `🚉️land`, not among the 36 and not handled here: `🎭️actor/🧵️shard-runtime/🟦️.ts`, `🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`, `🔌️plugin/🏗️build/🧩️driver-stages/🧪️tests/describe-source.test.ts`.
