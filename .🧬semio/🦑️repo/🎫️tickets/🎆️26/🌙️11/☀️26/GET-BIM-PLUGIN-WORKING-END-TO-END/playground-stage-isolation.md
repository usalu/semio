# Playground stage isolation: keep the long-lived server small

## Problem
`repo ./📜️script.ts dev playground bim react prototype` ran every preparation stage inside the one bun process that later serves Vite. Bun never returns transient peaks to the OS, so the RSS of that process only ratchets up. The last run was cancelled by the host warden at `playground:catalog-projection` holding 2123 MB against a grant of 1798 MB.

## Where the stages ran (before)
- Birth (`rootDevPlaygroundFreshCapabilitiesV1`, `🛠️dev/🌱️birth/🟦️.ts`): `reactPlaygroundGeneratedArgumentsV1`, the whole-tree registry and generated-owner scan, to declare the `generate` launches. It also imported the whole playground module into the root process.
- `serveRootPlaygroundV1` (`🛠️dev/🎮️playground/🟦️.ts`): `ensurePlaygroundCatalogV1`, session validation and staging, the same generated scan again, `ensureBrowserSupport`, `ensureBootComponents`, `ensurePlaygroundEngines`, `ensureRendererEngines`, and the `refresh` path that rebuilds stale models.
- Then `ActivationScript` and `ServeScript` (Vite).

## Measurement (baseline, `🗑️generated/s3/baseline-rss.txt`, `rss-by-stage.py`)
Sampled every second with `sample-playground-rss.sh`. The stage column is the last `[script]` line seen, so a row covers the work done after that line was printed. The root process restarted several times during the run because a peer left `driver-stages` inconsistent (see below), which gave several passes over the same stages.

| pid | last stage line | peak RSS MB of the worker |
|---|---|---|
| 50685 (root) | build:source-admission | 757 |
| 50685 | playground:session-validation (catalog projection + validation) | 1485 |
| 50685 | playground:generated-inputs (generated scan, birth and serve) | 1642 |
| 52423 | build:source-admission | 769 |
| 52423 | playground:session-validation | 1214 |
| 52423 | playground:generated-inputs | 1343 |
| 54663 | playground:session-staging | 1405 |
| 54663 | playground:generated-inputs | 1107 |
| 56258 | playground:session-validation | 1249 |
| 56258 | playground:generated-inputs | 1713 |

The growth is driven by three one-shot stages: the catalog projection and session validation (1.2 to 1.5 GB), and above all the generated-input scans (1.1 to 1.7 GB), which run twice per launch (birth and serve). The warden kill at 2123 MB was one process holding the retained peaks of several of them. Boot components and engines did not get measured in the baseline because the run never got past the generated scan.

## Design
One mechanism, schema first: `🛠️dev/🎮️playground/🧱️stages/`.
- `🧬️schema/🔣️.json`: the closed protocol (stages, request, result, size bound).
- `🟦️.ts` (client, light, never imports the playground module): `runPlaygroundStageV1(workspace, stage, input, {invocation?, environment?})`. It writes the request as a file in a private temp directory, spawns `bun 🧱️stages/📜️script.ts <request> <result>` with `runOwnedCommand`, hands the child the launch's issued invocation (`scriptInvocationEnvironment`, same as the custodian and the neutral children), the launch's lease control (`scriptCompilerAdmissionControlV1`, signal and finite budget) and `onProgress` that advances the parent's invocation and checks the lease. The child dies with its parent (`reapWithParentV1`) and on abort the whole tree is terminated. The result is read back from a file, admitted against the closed result schema and returned. The temp directory is removed in `finally`.
- `📜️script.ts`: child entry. It receives the invocation (`receiveScriptProcessInvocation`) when there is one, runs the stage and writes the result. Birth has no launch yet, so birth stages run without an invocation.
- `🏭️handlers/🟦️.ts`: stage bodies. They load the playground module lazily and call the same functions the launch called before.
- Stages: `catalog`, `session`, `generated`, `browser-support`, `boot-components`, `model-passes` (the stale `refresh`), `playground-engines`, `renderer-engines`.
- Memory admission: the stage child is a descendant of the root command, which holds the host-capacity grant (`dev playground`, 2048 MB). The warden counts a granted root as its whole tree and shelters descendants under it. Because stages run one after the other and exit, the tree is the small server plus one stage, and every stage peak is handed back to the OS when its process ends.
- The wgpu and native renderer branches and the source-cut (`--source-cut`) preparation path keep their in-process stages; they use the same `generated` stage at birth and in `serveRootPlaygroundV1`.

## Files changed
- New: `🛠️dev/🎮️playground/🧱️stages/🧬️schema/🔣️.json`, `🧱️stages/🟦️.ts`, `🧱️stages/📜️script.ts`, `🧱️stages/🏭️handlers/🟦️.ts`, `🧱️stages/🧪️tests/isolation.test.ts`, `🧱️stages/🧪️tests/🧫️fixtures/isolation.json`.
- `🛠️dev/🎮️playground/🟦️.ts`: new `ensurePlaygroundSessionV1` and `playgroundGeneratedArgumentsV1` (extracted bodies), `ensureBrowserSupport`, `ensureRendererEngines`, `ensurePlaygroundEngines`, `ensureBootComponents` exported, `serveRootPlaygroundV1` runs the stages through the client.
- `🛠️dev/🌱️birth/🟦️.ts`: the birth scan runs through the `generated` stage; the root process no longer imports the playground module at birth.
- `🛠️dev/📖️texts/🔣️.json`: `playground.stage-request-invalid`, `playground.stage-result-invalid`, `playground.stage-requires-the-launch` (en, de).
- Ticket tooling: `sample-playground-rss.sh`, `rss-by-stage.py`, `rss-by-stage-tree.py`.

## Measurement after (`🗑️generated/s3/after-rss.txt`, `rss-by-stage-tree.py`)
| root | what | peak MB |
|---|---|---|
| root process (the restarting wrapper) | whole run | 207 |
| `worker` process (does the dispatch and holds the grant) | whole run | 157 |
| stage child, generated scan (birth) | | 1029 |
| stage child, generated scan (serve) | | 1014 |
| stage child, catalog | | 429 |
| stage child, session | | 212 |
| stage child, browser-support | | 93 |
| stage child, boot-components | | 1044 |
| whole tree at any instant | | 1291 |

The tree peak is 1291 MB against 2123 MB before (and a grant of 1798 MB). The server-side processes stay at 50 to 210 MB and no longer ratchet; each stage gets its memory back.

## Verification run and what blocked it
The real command reached `playground:stage:boot-components` three times and failed there each time, then restarted on its own (`Restarting with the current implementation (n of 6)`):

`Export named 'requirePreparedPrototypeComponentV1' not found in module '.../driver-stages/📸️plan/✅️held/🟦️.ts'`

`driver-stages/🟦️.ts` (lines 7 and 213) imports `requirePreparedPrototypeComponentV1` from `📸️plan/✅️held/🟦️.ts`, which does not export it, and no file in the tree defines it. `git diff HEAD` is empty for both files, so this is committed breakage from another change, not from this work. The same message was already in the earlier run log (`s2/playground.log`). The `boot-components` stage has to wait for that to be repaired; engines, activation and Vite were not reached, so a steady server RSS could not be measured. The run was stopped (process group SIGTERM) afterwards.

## Tests
- `repo test-file 🧱️stages/🧪️tests/isolation.test.ts`: 6 pass, 0 fail. It checks the closed request and result schemas against 12 request and 7 result vectors with our validator and with Ajv (independent library), the result reader (missing, malformed, oversized, wrong stage), the protocol/schema stage lists, that an invalid request is refused before spawning, and that a stage run in a real child process fails on its own (exit 1 with `stage-requires-the-launch`) without growing the parent's RSS.
- `repo typecheck` could not complete: it waited 580 s for 4096 MB that this host could not provide and was terminated. Types were reviewed by hand only.
- `🌱️birth/🧪️tests/playground-budget.test.ts` fails at its first line: its fixture request (`stdio-pdf-1-7`) is not admitted by `rootDevPlaygroundRequestV1`, so the birth function answers `null` before any code changed here runs.
- `🌱️birth/🧪️tests/🟦️.ts` (the big birth suite, it scans the whole tree in process at import) was killed with SIGKILL after 8.8 s by host memory pressure, so it is not verified. Its playground cases now run the birth scan through the `generated` stage child with the environment overlaid on `process.env`.
- Logs and sampler tables: `🗑️generated/s3/` (`baseline.log`, `baseline-rss.txt`, `after.log`, `after-rss.txt`, `birth-tests.log`).

## Follow-up 2: unbooked stage children, the 1280 MB figure, stale probes

Why the stage asked for 1280 MB: that figure is the declared estimate of the stages `generated`, `boot-components` and `model-passes` in `🧱️stages/🧬️schema/🔣️.json` (`grants`), not the root's figure; the root's 1280 MB is a coincidence. The gate then credits a request the unused part of the grant of an ancestor (`creditHostRequestV1`: reservation of the ancestor less the tree it holds), so a stage declared at 1536 MB books only about 430 MB at the machine and the rest rides on the unused reservation of its root. While the host cannot give even that, the stage waits at the machine ("work has to run ... rebook the reservation": the retained reservation of the root is being re-booked) or takes a nested lease from the root.

Root causes found with the subject snapshots (`🗑️generated/s3/run*-subjects.txt`, sampled from the warden state every 3 s):
1. The stage child was its own subject all along (kind `playground-stage`), but it was judged against the nearest booked ancestor (the root) whenever its own grant row did not exist yet or was credited down.
2. The footprint probe of the root tree (phys_footprint, includes compressed pages) was reduced by the resident set of nested subjects only; the stage's compressed pages stayed in the root. The probe also kept a cached value from the time the stage lived and charged it to the root after the stage ended (the root was cancelled with "1464 MB" while it held 100 MB).
3. The credited grant of the stage (about 430 MB) did not cover the stage that works on the credit of its root.

Changes (all in the warden unless noted):
- Kind `playground-stage` carries `ownGrant` (2048 MB): such a subject never shelters below an ancestor; while its own request is pending or unbooked it is judged against `ownGrant`, and its megabytes are never counted into the tree of its root (`grantedWardenSubjectsV1`, oracle and fixtures follow).
- A grant held below the grant of an ancestor is covered by its own reservation plus the unused part of that ancestor's reservation (less the tree it holds and the grants of its other children), the same accounting the gate uses to credit it. The stage entitlement is therefore its declared estimate, and the root keeps only itself.
- The loop probes the footprint of every subject nested below a capped subject, subtracts their footprints (not only their resident sets) from the capped one, and drops a cached footprint when the set of nested subjects changed.
- Declared per-stage estimates were raised to the measured peaks plus margin: catalog 1792, session 512, generated 1792, browser-support 512, boot-components 2048, model-passes 1536, playground-engines 1024, renderer-engines 1024 MB (measured RSS peaks: 1157, 178, 1083, 120, 1231).
- Rejected: an exclusive key per stage to opt out of leases and credit. On a starved host the stage then waits for memory that only the root's own (waiting) grant holds, and the gate refuses it as a deadlock.

Tests via `repo test-file`: warden 86 pass (a loop test for nested footprints and one for the stale cache), nested-grants 4 pass, stages isolation 7 pass, resident-servers 9 pass. Python oracle `--check` passes.

Real runs (logs in `🗑️generated/s3/`): the sequence of attempts moved the failure from the root to the stage and then past it. run5: root cancelled by a stale footprint (1464 MB vs 692 MB). run6/run7: the stage itself cancelled at 698 MB against 640 MB and at 444 MB against 369 MB (the credited booking). run10: all stages through browser-support passed and `boot-components` died at 1138 MB against 1134 MB (the entitlement ignored the part of the credit already booked). run11: the same, 1167 MB against 1130 MB, which led to the final accounting above. The runs after that were blocked by an unrelated import error from another change (`sceneOverlayLaneWire` missing in `🎬️scene/🛤️lanes`).

Open: the final confirming run could not start. Since about 21:00 every launch of the command fails at load with `SyntaxError: export 'sceneOverlayLaneWire' not found in '../../🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🟦️.ts'` (log `🗑️generated/s3/run15.log`): `📦️packages/🟦️typescript/🟦️.ts` re-exports it from `🛤️lanes`, but the function now lives in `🚚️lane-contract/🟦️.ts`. That is another agent's in-flight change, not touched here. The last run that reached the stages (run11, before the final entitlement fix of the credit) died in `boot-components` at 1167 MB against 1130 MB; with the final accounting the entitlement is about 2100 MB.

## Follow-up 3: the root killed at 810 MB, and a bulk revert at 20:58

Findings:
- Why the root was admitted with 768 MB: the resident-servers table had lost its `grantMegabytes` row (overwritten at 20:58:40), so the root fell back to the flat command grant of the script class (768 MB, `policy.kinds.script`), not to a learned estimate. Only `serviceMegabytes` rows (the stdio server) had a different path in `📜️script.ts`.
- Why the root held 810 MB: it was not bootstrap memory and not a stage child counted into it. The same bulk overwrite had also removed the stage routing from `serveRootPlaygroundV1` and `🌱️birth`, so the root ran the catalog projection and the generated scans itself again (root RSS 500 to 1568 MB in `run16`/`run18`, the log showing `playground:catalog-projection` and `playground:generated-inputs` from the root pid). With the routing in place the root holds 90 to 175 MB at the start (runs 9 to 11) and the module imports alone cost about 170 MB (measured with a scratch script).
- The bulk overwrite (about 40 files stamped 20:58:24 to 20:58:40, not caused by this task) restored older versions of: the whole `🧱️stages` directory (client, `📜️script.ts`, schema grants, isolation test), `🎮️playground/🟦️.ts`, `🌱️birth/🟦️.ts`, `📖️texts/🔣️.json`, the warden schema kind `playground-stage`, the warden loop (`measure`), the warden tests, the resident-servers table, test and schema, and in other areas `driver-stages/📸️plan/✅️held`, `🧩️component-stage` and the `🧑‍💻dev/🧩️contribution` schema.

Repair done here (replayed from the edit history of this task, then re-verified): stage routing in `serveRootPlaygroundV1` and birth, stage texts, stage client, `📜️script.ts` with its own host-capacity grant, per-stage grants (catalog 1792, session 512, generated 1792, browser-support 512, boot-components 2048, model-passes 1536, playground-engines 1024, renderer-engines 1024), warden kind `playground-stage` with `ownGrant` 2048, the loop's nested footprint probe with its shape-keyed cache, and the warden tests.

New for the root: the resident-servers row `dev playground` now carries `grantMegabytes` 1024 (schema property `grantMegabytes`, reader `residentGrantMegabytesV1`, passed as `megabytes` by `📜️script.ts` when the row is no stdio service). 1024 MB is the root plus its Vite worker and the module bootstrap (measured 90 to 455 MB root RSS, the worker adds 200 to 300 MB); the stages book their own grants.

Tests via `repo test-file`: warden 86 pass, nested-grants 4 pass, stages isolation 7 pass, resident-servers 9 pass (one new test).

Blocked: the real run cannot start. The importer `driver-stages/🟦️.ts` still imports `requirePreparedPrototypeComponentV1`, but `driver-stages/📸️plan/✅️held/🟦️.ts` (reverted at 20:58:32) no longer exports it, `componentStageTargetV1` has lost its third parameter and `parseDevPrototypeComponentV1` is gone from the contribution schema, while their tests (`prototype-target.test.ts`, `prototype-component-graph.test.ts`) are still there. That feature belongs to another change and has to be restored by its owner; rebuilding it blind would collide with theirs. Load check: `bun` import of `🎮️playground/🟦️.ts` fails with `Export named 'requirePreparedPrototypeComponentV1' not found`.

## Follow-up 4: missing exports restored, next blocker is cargo membership

- `ensurePlaygroundSessionV1` and `playgroundGeneratedArgumentsV1` were restored in `🎮️playground/🟦️.ts` (identical to the copy under `.cache/f/lost/1796965467462-000061-g1-server/`; export lists and line count match).
- New test in `🧱️stages/🧪️tests/isolation.test.ts` imports the playground module and asserts every `playground.*` name used by the stage handlers is an exported function (8 pass). The handler and birth modules also load.
- Real run 19 (env as specified, log `🗑️generated/s3/run19.log`): admission root 1024 MB, stages catalog, session, generated, browser-support passed; no warden cancellation. `boot-components` then failed with "Cargo workspace has no current source-bound members: 🌎️hub/🧩️compositions/🪵️sourcing/Cargo.toml" (thrown by `🗂️workspaces/🦀️cargo/🟦️.ts` `membersPlan`, via `ensureBootComponents` -> `prepareComponentOwnersV1`). That is outside the stage isolation work: the sourcing `Cargo.toml` and `Cargo.lock` carry the 20:58 mtime of the bulk revert, so the source-bound member selection (`selectPlan(...).directory === owner.directory`) matches none of its four members. The run was stopped; no server is running.
