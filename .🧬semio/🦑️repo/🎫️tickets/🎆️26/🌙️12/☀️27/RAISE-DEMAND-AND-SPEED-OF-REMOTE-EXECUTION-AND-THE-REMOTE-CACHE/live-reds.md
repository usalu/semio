# 🔴️ The 12 tests red on live: cause, author, decision

Authors are machines from the store's journal (`file-history.py`, read-only). All repairs are written, none has run yet. The 13th red ("wire records") is repaired by `remote-lock-schema-stage`.

| Test | At fault | Cause | Repair |
|---|---|---|---|
| `🔎️why` (3) | code | `need.ledger.roomMegabytes` at most 8192 in the load report schema, 16384 in the need policy: a machine with more room cannot send its report. Measured with a probe; on the hub 22 failed reports today | `load-report-room-stage` (2 files), with a test that ties both numbers |
| `offload/🧪️tests` | code | `wasmLinkedFloorMilliseconds` in the policy, not in the schema (g1-m14, 20 Dec 12:14) | field described and required |
| `remote-operation` progress | code, lost | line reader by g1-m07 (21 Dec 09:22), overwritten by g1-m17 (22 Dec 06:39, put without a base) | restored from the store; the line limit it reads was in no schema version found, now 4096 |
| `⏱️timeouts` | code | since 19 Dec 20:32 (hub) a health attempt is dropped after 8 s; a cache that needs 10.5 s never answers in time | the silent attempt stays open while the next one asks; new test |
| `placement-budget` | test | since 22 Dec 20:09 (hub) a test file asks for the need of its class, 1536 MB, not 3072 | oracle follows; one case more |
| `test-file/🌐️remote` | test | since 20 Dec (g1-m07) an unmet need is `incomplete`, never `passed` | expectation stricter |
| `🧷️memo-root` (2) | test | errors are key and values, the text is made at the boundary | key and refusal compared exactly |
| `🧭️peers` | test | since 24 Dec 21:23 (hub) an own store without `v1/origins` counts as unreachable; the test store had none | the folder is created, as in every real store |
| `🎟️lease` (report carries the ledger room) | test | fixed floor of 3276 MB, 20 % of 16 GB; the policy keeps 2457 MB there now, and the ledger uses the policy. With the real floor the need decision admits exactly the ledger room in all 13 probed cases where there is room | the test asks the policy for the floor |
| `📊️status-contract` | test | rule of the disk images of the store, removed on purpose; restored by mistake on 20 Dec 17:27 and put back at 20:03 (hub) | this one test removed, the others of the file stay; the three suites below `🗄️cas/🧪️tests` are already deleted by `b7-2-source-stage` |

## Not claimed

The effect of the 8192 limit is proven for the hub. A 16 GB worker has that much room only when almost empty; its log was not read.

## What the removed volume rule wanted (`casOwnedVolumePartitionV1`)

1. A store root mounted from its own disk image is measured as that volume, not as the disk of the host around it.
2. Its free bytes are the smaller of the free bytes inside and what the host can still give: the slack the image already holds, plus the room of the host above its reserve, plus the reserve of the volume.
3. It is "host bound" when the host has less room than the image may still claim; then deleting inside gives the host nothing, so no collection starts for it and the cap never falls below what is stored.
4. The status of the cache server was to show both numbers (`casCapacity.ownedVolume`: free inside, free and reserved on the host).
5. Last full version: `partition/🟦️.ts`, sha256 `36c42d55d8a12cc4…` in the store. Removal: `☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/storage-without-disk-images-design.md`; the mistaken restore: `lost-exports-2026-12-26.md`.

Left over: the optional `hostBound` in `partition/🟦️.ts` is read but set by nobody I found. Not touched.

## Three more, reported by the change-sets session (09:14, plain bun, data file swapped in)

Both files stop earlier with "Cannot find module" until `test-data-stage` is live.

| Test below `📚️library` | Symptom | State |
|---|---|---|
| `🏗️build/🕸️graph/📥️load/🧠️admission-memo`, "one memo lookup materializes its rows once…" | rows read twice, expected once | code: `observeOwnerFactsMemoizedV1` asks `memoized.rows` anew at every use, and each time may unpack the rows. The test came alone (g1-m01, 17 Dec 20:11); no stored version of the source reads once. Repair: read once per lookup. Wait for 5a8, which changes the file; g1-m18 also edited it on live today 08:00, 08:13 and 09:02 |
| `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🔁️churn`, "member identity refuses removal, recreation and changed bytes…" | `toBeGreaterThan` fails | code: `assertMembershipManifestsCurrentV1` and two helpers exist in no stored version; the test came alone (g1-m08, 17 Dec 12:25). Without them, `publishMembership` checks only the workspace manifest, not the members, before it writes. Found on g1-m20 (a5fa339b, 26 Dec 20:07, never sent) and taken over in `membership-identity-stage`, with one change: identities are recorded only for a write, not for the read-only check. Not run yet |
| same file, "registry directory custody depends on children the discovery actually examines" | `toEqual` fails | data: `member-identity.schema.json` was missing in `test-data-stage` too; found on g1-m03 and added there |
