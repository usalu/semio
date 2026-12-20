# Remote `run` upload stall (2026-12-19)

## Measurement
- A `run` request uploads 4 blobs, about 1.5 KB: `request.json` (about 1.3 KB, the replica cut is 964 bytes of cursors, referenced not copied), the Directory, Command and Action protos (`🚀️offload/📜️action` `shipOffloadActionV1`, called from `🛰️remote-operation/🔌️client`). No source cut or content is uploaded; the overlay is empty for `run`. Hashing is under 2 ms.
- Client phases (probe through the real session and `shipOffloadActionV1`, before the fix): prepare 1 ms, `FindMissingBlobs` 28 ms (1 batch), then 4 parallel PUTs (bounded 8), all answered `507` after 23.8 s. Concurrent PUTs all wait the same time (shared admission), so 2, 5 or 17 requests stall alike.
- Not the cause: hashing, sequential PUTs, the missing-blob check, bytes, the coordinator load (the cache host is this machine, `/healthz` answers in 1 s under load).

## Root cause
The cache host sat below its hard reserve (free 72 GiB, reserve 74.11 GiB) with the store (39.3 GiB) over its cap (37 GiB) and nothing collectable (pins `remote-cache-live-*` 23 GiB, unit caches). The guard (`🗄️cas/🚦️guard`) refused every write, even 5 bytes, only after waiting `admissionBudgetMs` plus the sweep (23 s) with `507 Insufficient storage`. The client turned that, with the 503 retries and the fleet 507 memo, into "upload timed out after 60 seconds. Last stage: uploading content" (about 89 s with cleanup).

## Fix (schema first)
- `🗄️cas/🧬️schema/🔣️.json` `Admission.controlBytes = 262144` with EN/DE comment: control data (request, action, command, directory blobs) is never held back by the cap or by a futile collection, only by the hard floor (`hardFloorShare` 0.5 of the reserve); it never waits for a collection, a background sweep starts instead.
- `🗄️cas/⚖️budget/🟦️.ts`: pure `casControlWriteV1`; `🚦️guard/🟦️.ts` uses it before the census/verdict in the refuse branch (content writes unchanged, a 262145-byte write is still refused).
- Vectors `⚖️budget/🧪️tests/🧫️fixtures/🔣️.json` `control` (7 rows: incident, size bound, hard floor edge, empty, fits), independent Python oracle `🐍️.py`, test in `⚖️budget/🧪️tests/🟦️.ts`; guard tests `🚦️guard/🧪️tests/🟦️.ts` (incident admits 0/4096/262144 bytes in under 2 s, refuses 262145 and anything below half the reserve). Results: budget 9 pass, guard 10 pass, cas main 76 pass / 1 known failing (`workspace source closures ...`, fails without this change).
- Client unchanged: a load-scaled or progress-based upload deadline would only hide a refusal; the upload is 1.5 KB and now takes 71 ms. The client already fails fast with the typed store-full fault for content writes.

## Delivery and verification
- Promoted (`b82609c09202`); the cache sidecar handed over itself (pid 3495 to 37151). PUT of a small blob: `507` after 24 s before, `200 Stored` in 14 ms after.
- Upload probe after: 4 blobs, 71 ms in total (was 23.9 s then refusal).
- 5 concurrent `fleet run --on=any run ... component-pass-<name>` (cad aec-building, spatial-shape, aec-building-energy, aec-building-structure, process-extension-wood): none stopped in the upload; two were `run accepted` by g1-m15 and g1-m14, two ended `declined (execution: queue-timeout)` (scheduler queue), one in the worker graph read. Logs in `🗑️generated/upload/v-*.log`. Remaining fan-out blockers are on the worker/scheduler side, not the upload.
- Caveat: the disk is still under the reserve (free about 72 GiB of 74.11 GiB); content writes above 256 KiB through the cache remain refused until the pins/unit caches are freed or the disk has more room.
