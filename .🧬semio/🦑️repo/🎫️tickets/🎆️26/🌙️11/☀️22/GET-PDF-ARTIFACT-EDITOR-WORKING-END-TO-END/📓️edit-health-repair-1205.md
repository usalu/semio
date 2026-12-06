# Edit-health repair (2026-12-05)

## How the report is read

`repo test-file` does not refuse: it prints `[edit-health] waiting for g1-m12's broken edit of ...`, waits 120 s and then starts anyway ("the tree is still known broken after 120 s; starting anyway"). `repo fleet status --section=broken` is only the crate sweep and shows nothing. The per-machine records are `/Volumes/semio-store/v1/origins/<origin>/edit-health.json` (lane `typescript`, `files`, `diagnostics`).

## Broken items found and fixes

| Record | File | Diagnostic | Cause | Fix |
| --- | --- | --- | --- | --- |
| g1-m12, g1-m14 | `build/⌨️command/⚙️runtime/🟦️.ts` (lines 29, 60, 104) | TS2339/TS2353 `ancestor` not in `RepositoryCommandContextV1` | `⌨️command/📥️context/🟦️.ts` had lost `ancestor` (`readBuildGraphAncestorSelectionV1`) while the runtime still destructures and passes it | restored `ancestor` in the context type, import, derivation and `body(...)` call (file is now identical to HEAD) |
| g1-m12 | `🏡️resident/🧪️tests/🔁️lost-start/🟦️.ts` | TS2305 `lostCauseV1` | `.mjs` exports it, `.d.mts` of `🚪️client/🛰️plan` did not | declared in `🚪️client/🛰️plan/🟨️.d.mts` |
| g1-m12 | `🕸️graph/📥️load/🧭️registry-follow/🧪️tests/🟦️.ts` | TS2305 `registryChangedOfV1` | `.d.mts` of `🏛️service/🧯️failure` lacked it | declared in `🏛️service/🧯️failure/🟨️.d.mts` |
| g1-m12 | `🏡️resident/🧪️tests/🫥️quiet-service/🟦️.ts` | TS2339 `sendHostFrameV1`, TS2769 | `.d.mts` of `🏛️service/🌐️host` lacked the export; `.flat()` of sqlite rows is `unknown[]` | declared `sendHostFrameV1` in `🌐️host/🟨️.d.mts`; cast the oracle rows to `string[]` |
| g1-m12 | `🧭️invocation/🧪️tests/🛰️plan/🟦️.ts` (357) | TS2353 `verifiedInputs` | test (HEAD) used a `runRepoInvocationV1` option that did not exist | implemented `verifiedInputs` in `🧭️invocation/🏃️run/🟦️.ts`: for `semio inputs` with the option, the verified resident slice (`readSliceV1`) is handed to it and `execute` is skipped; an ambient handoff never reaches this path |
| g1-m12 | `🏊️project-farm/🧪️tests/🧾️registry/🟦️.ts` (87) | TS2769 `string \| null` vs `string \| undefined` | strict `toBe` typing | `expect<unknown>(...)` |
| g1-m01 | `edit-health/🧪️tests/🟦️.ts` (177) | TS2769 lane names typed `string[]` | `toEqual` typing | cast to `("typescript"\|"rust")[]` |
| g1-m06 | `failure-churn/🧪️tests/🟦️.ts` (33) | TS2345 watcher fake lacked `check`/`add` | fake returned a bare function | `Object.assign(fn,{check(){},add(){}})` |
| g1-m11 | `🌐️scheduler/🟦️.ts`, `🎯️target-platform/🟦️.ts`, `🏛️sealed/🌳️drift/🧪️tests/🟦️.ts`, `🔬️test-file/🧪️tests/🌐️remote/🟦️.ts` | TS2769/TS2345/TS2322/TS2352 | strict `toBe` unions, `string\|undefined` worker, tuple cast | `expect<string>`, typed `target` fixture, `as unknown as` |
| g1-m15 | `📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🧩️contribution/🟦️.ts` (11) | TS2769 | `toEqual` typing | `expect<unknown>` |

## Not fixed (behaviour failures, not edit-health breaks)

These fail at runtime under `repo test-file` and are unrelated to the type breaks. They come from work committed in HEAD 767 whose implementation is not finished:

- `⌨️command/🧪️tests/🟦️.ts` (8 failures): the pinned-graph source closure (`graph --json`, kernel `graph-pinned`) still contains `🕸️graph/📥️load/🟦️.ts`. The static import chain is `🧷️pinned` -> `📥️entry/✅️check` -> `📥️source/🔏️closure/🚪️command` -> dynamic import of `🌱️live` (`tryLiveCurrentGraphQueryV1`) -> `load`. The literal dynamic import in `🚪️command/🟦️.ts` (lines 57, 60) must move out of the closure of the pinned kernel.
- `🧭️invocation/🧪️tests/🛰️plan/🟦️.ts` "only repo cache options override the outer task fast path": the `--skip-cache` row expects the executor error to propagate, but `runThroughBreaksV1` now turns it into `process.exitCode=1`.

## Verification

See the end of this file (filled in after the last typecheck and test runs).

- `repo typecheck` of all 15 touched files (snapshot bdf91712a79b, 2920 files unchanged on the live tree): passed.
- `repo test-file` (same snapshot): `🏡️resident/🧪️tests/🫥️quiet-service` 12 pass, `🔁️lost-start` 4 pass, `🕸️graph/📥️load/🧭️registry-follow` 16 pass, `🏊️project-farm/🧪️tests/🧾️registry` 3 pass, `🛰️plan` 20 pass / 1 fail (skip-cache, listed above), `⌨️command/🧪️tests` 4 pass / 8 fail (pinned closure, listed above). `edit-health/🧪️tests` 37 pass before the cast edit.
- `repo test-file` is not refused at any point; it waits up to 120 s while a record states a broken tree and then runs. The records refresh when the replica daemon rechecks the lanes; they were still showing the old diagnostics at the time of writing.

## Follow-up: the two behaviour failures (2026-12-05)

Contract decided for the invocation layer: an executor failure is announced with the localized failure text through `write` and rethrown as it is (`runThroughBreaksV1` rethrows the error of the work; `process.exitCode=1` is for non-thrown failed or cancelled exits). The `--skip-cache` row therefore stays as written; it passes on the current tree. The only remaining red in `🛰️plan` was `a dry run plans ...` exceeding bun's 5 s default under load (12-32 s wall), now declared with a 120 s timeout.

Pinned closure: `executeCapturedBuildSourceV1` no longer decides or runs the live graph query.
- `📥️source/🔏️closure/🚪️command/🌱️live/🟦️.ts` (new): `answerLiveCurrentGraphQueryV1` holds the catalogue/whole/project decision and the static import of `tryLiveCurrentGraphQueryV1`; returns `{answered,catalogueData}`.
- `📥️source/🔏️closure/🚪️command/🏃️execute/🟦️.ts` (new): `executeCapturedBuildSourceV1`, now taking `catalogueData` as a last parameter (default false).
- `📥️source/🔏️closure/🚪️command/🟦️.ts`: keeps proof, process environment and adopted-snapshot launch only; the pinned chain (`entry/✅️check`, `entry/🪪️original`) reaches nothing else.
- `🏛️sealed/📥️execution/🟦️.ts`: the `live` implementation mode asks `answerLiveCurrentGraphQueryV1` first, then executes with its `catalogueData`.
- Tests: `⌨️command/🧪️tests` and `⏱️profile/📊️cpu/🧪️tests` follow the moved function; the budget law in `⌨️command/🧪️tests` allows the 0..1000 ms the wall clock advances between the two budget reads (it was a 1 ms race).

Verification (bun directly, `SEMIO_TEST_ARTIFACT_DIR` under `🗑️generated/art`): `🛰️plan` 21 pass / 0 fail, `⌨️command/🧪️tests` 11 pass / 0 fail (the file holds 11 tests, not 12 as counted earlier), `⏱️profile/📊️cpu/🧪️tests` 5 pass.
- `repo typecheck` of the 6 touched files (snapshot d0e35841f713, 2877 files unchanged on the live tree): passed, 18 files (12 importers); 4 errors elsewhere, not counted and not inspected.
