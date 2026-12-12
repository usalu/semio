# Browser Build-To-Serve Grant Handoff

No live grant, process, Warden, source or browser was changed. The staged files are a closed schema, neutral decision vectors and a TypeScript model only; they are not a production control or proof of a real process tree. They describe the minimum invariants to check before engineering an owner-issued build-to-serve handoff. The fixture numbers (2048/768/600/128 MiB) are illustrative inputs, not measured policy or a recommendation for the current publisher.

## Required transition

The existing grant owner must retain the original build reservation while it obtains a readiness witness tied to the same endpoint, held source-cut digest and qualified artifact/activation receipts, and while all initial build children, product publication and associated growth work settle. The demand producer and any other lazy build entry must first enter an owner-enforced quiescence fence: no new work can start, and existing work must drain. Under that same fence the owner binds an observation of the complete actual charged process tree, including relevant attached descendants, to the grant ID, PID, birth/start and boot identity. Identity must be checked before and after bounded stable observations; missing, partial, stale, unstable, wrong-epoch or unverifiable observation retains the full build grant. Use a policy-defined minimum and headroom above the observed tree, with no silent zero sample and no invented universal fixed service size.

Only the grant owner may commit a reduction, on its existing receipt, after rechecking the fence, epoch, source proof, readiness, processes and measurement. The owner must serialize that commit against new demand so no compile can enter between observation and shrink. Until the same receipt visibly contains the reduced reservation, the old reservation remains authoritative; failure or cancellation leaves it in place. There must never be two independently spendable grants or an unaccounted interval. The service and cut stay alive through the transition. A ready TCP socket alone is insufficient to identify the exact publication.

A lazy demand must acquire the same fence before dispatch, hold its pending request and reacquire the full required build budget through normal fair admission before starting any materialization, compiler or growth worker. A partial grow is not permission to start: continue waiting until the full required amount is admitted, or cancel while retaining the currently accounted service/partial grant. Once work is complete, the owner can repeat the entire ready/quiesce/measure protocol; it may not reuse a stale pre-work sample. Other work must not be disabled or reported healthy merely to gain capacity.

## Source fit and missing control

- `🎫️gate/🟦️.ts:41-48,842-853` exposes owner-local `HostCapacityHandleV1.shrink` and `grow`. Shrink and grow serialize in the owner's `growsBefore` chain, and the grant write uses staged JSON/rename (`🎫️gate/📖️status/🟦️.ts:100-104`). That is a candidate for an in-place reservation update, but shrink alone does not establish a worker fence or validate a ready/cut/tree witness.
- `📡️sampling/🟦️.ts:336` provides platform process-tree observation; `🎫️gate/🟦️.ts:708` already samples the owned tree with attached/excluded scope. A numeric sample alone does not prove complete root identity, quiescence, or a fresh tree. Existing identity/birth and boot helpers must be applied around the actual observer.
- `🎮️playground/📸️prepared/🟦️.ts:67-94` retains the source-cut proof, prepares renderer, boot component and activation, then holds `withPreparedComponentDemandV1` while the resident overlay child runs. Its child receives an owned channel, but the readiness callback is not the outer grant owner's resize handle.
- `🎮️playground/🧩️demand/🏭️producer/🟦️.ts:27-31` is a concrete lazy producer that enters `buildComponentClosureV1`; it must participate in the fence/readmission before that call. All other paths that may materialize or rebuild must be enumerated and fenced too.
- `♻️activation/🌐️serve/🟦️.ts:166` marks its serve lease on TCP readiness. A new authenticated receipt-bound readiness acknowledgement must bridge that child to the retained-cut owner; the current callback alone does not prove the endpoint's exact served cut or absence of concurrent demand.

The fixed external `capacity run` wrapper owns its grant and may be a different process/implementation from the playground child. Existing child phase marks are not an authenticated two-way reservation handoff. A complete production change therefore needs a closed, owner-issued request/acknowledgement and an atomic fence shared by the wrapper, prepared source/cut holder, serve child and every lazy-work entry, plus parity for whichever native and TypeScript gate implementations admit that command. Neither an arbitrary child calling shrink nor replacing the grant with an uncoordinated second service grant is justified by the existing APIs. No source patch is staged because that cross-process fence and authority are not yet present.

## Bounded proof and limits

`browser-grant-handoff-test.ts` ran under `repo tools exec --light bun` as `20261210T064906994Z-5099-931qan`: 25 language-neutral fixture cases passed against an independent SQLite decision oracle, and AJV validated the closed input schema including a negative additional-field case. Cases include owner/PID/start/boot/cut changes, stale epoch/time, missing or incomplete/unstable samples, worker/demand/fence/readiness failure, insufficient service budget, cancellation, queued rebuild and successful readmission. The model accepts `fenced`, `artifacts`, `sampleComplete` and `admitted` as input witnesses; it does not implement or prove how they are produced, atomicity across processes, policy sizing, Warden accounting, platform measurements, or actual endpoint receipt. No measured memory improvement or current-run compatibility is claimed.

## Source fingerprints at this audit

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts`: `a52edf7aaa1ee804a35f9953fd77e3ca5415a378f2b55c010cbe4a10d9b9048b`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts`: `7b27fbea153b874491509daf20bb9f268b55afda092d99d4286f78f65d4c810d`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts`: `0533dba8631616076b8c926086f3f7d0491eef3cb9ca19f6a151a75b480d2ffc`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🏭️producer/🟦️.ts`: `34bb9f1a56a2dbbf50ce598f8a60c1a4a34834164eac93db13185916bfcc5bf5`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts`: `b0f4f2680b2a1b82e4660ffc7d6a0fb9f175424dc8185044587a285deb08e3ff`

## Staged input fingerprints

- `browser-grant-handoff-schema.json`: `8d83a209b71fbd0206c53327778587a0d6a1b2d6a866bb8789eb1a7c06b71cf8`
- `browser-grant-handoff-fixture.json`: `9fd7fcda2689b7039e9cea4092a423f89118365cb0f620bc890aeb8a05228dd4`
- `browser-grant-handoff-model.ts`: `f55e43386dc1e82b4967b2e30003d994bf23fd49009d4ece08072ab0ec8a8864`
- `browser-grant-handoff-test.ts`: `1b25f36e2b412de1163bacbd4a4aecfb96a9e56cb814bfe82fd50061ad97c68b`
