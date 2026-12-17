# Unit-cache fleet uploader churn (Dec 15)

## Root cause

Two defects stacked.

1. Why every upload was denied (documented, not a bug of this machine).
   `g1-server` retired this origin (`g1-m10`) on 2026-12-12: `/Volumes/semio-store/v1/origins/g1-m10/retired.json`, reason "stale-base-write ... paused until it runs the stale-base guard (publish level 2). Undo: bun sw-retire.ts g1-m10 undo". A retired origin keeps its `cache-read` access (GET/HEAD answer 404/200) but its `cache-write` signature is refused. Probe with the machine's own signer: `GET /ac/<key>` 404 (authorized), `PUT /cas/<key>` **401 Unauthorized**. Local keys match the registration (`cache-read`, `cache-write` verified), the token is absent on purpose (credential is the signing identity, `tokenFrom: fleet-identity`). It is an administrative pause by the fleet admin, not a local misconfiguration, so it was neither "fixed" nor undone here (lifting it is the admin's `sw-retire.ts g1-m10 undo`, a control only others manage). With the new gate the machine now idles and probes once per hour until the credential changes or the admin lifts the pause.

2. Why a denial flooded the filesystem (the bug).
   `drainUploadsV1` handled a not-usable client (`denied`/`down` breaker, 15 s window) per job with `wait()`, which called `rewriteJobV1` (write temp file + rename) for every one of the ~3,946 queued jobs, stamping `notBeforeMs` and `deferredBy`, then again after the delay of `retryBackoffMilliseconds` (15 s, jittered 0.5-1.5x), with no growth. Result: ~3,000 files rewritten per minute for 25 h, each rename an FSEvent: `fseventsd` grew to 6.3 GB. Nothing bounded the queue either: jobs that were never started (always deferred first) were never reached by the 24 h age check, and producers kept queueing units that could not be sent.

## Fix

- New `UploadGate` (schema `🧬️schema/🔣️.json`, module `📤️uploader/🚧️gate/🟦️.ts`): per-reason (`denied`, `down`, `capacity`) exponential windows `retryBackoff * 2^(n-1)`, capped at 5 min (`down`, `capacity`) and 1 h (`denied`, `uploader.deniedMaximumBackoffMilliseconds`). A refusal inside an open window changes nothing. Persistent denials live in ONE small file (`fl/uploader.gate`, written once per window, never per job); transient reasons stay in memory. A changed signature (endpoint, generation, token, mtime of the `cache-read`/`cache-write` keys) forgets the gate, so a new credential is tried at once.
- Drain loop: while the gate is closed no job starts, no job file is written; the loop only idles (a stat of the identity file and keys every 2 s, a directory listing every 30 s for expiry). The per-job `deferredBy` field is removed from `SpoolJob` and from the code (no legacy); deferrals are in memory (`dueAt`).
- Queue bound: while gated, jobs older than `uploader.deniedJobAgeMilliseconds` (6 h; 24 h otherwise) expire through the existing expiry path (`upload-expired-denied`), and the queue is capped at `uploader.deniedMaximumEntries` (1024) shedding offers first, then the oldest (`upload-shed`). Producers (`shareFleetUnitV1`, `offerFleetUnitV1`) queue nothing while `denied` blocks and report `upload-denied`, so the spool cannot regrow.
- Real retries after contact (server busy/full, 5xx) keep the existing per-job backoff.

## Evidence

- Journal: `x/uploader.jsonl` `remote-skip ... upload-deferred: denied`, `waitedMs` up to 83.8 M ms; queue 3,946 files; `fl/denied` held `http://192.168.178.70:6094|13|` (empty token fingerprint = signing identity).
- Server status (`repo remote-cache status`): reads authorized, `fleet.denied.retired: 95`, this origin `retired.json` as above.
- Signed probe (`uploader-denial-probe-dec15.ts`): GET/HEAD 404 (authorized), PUT 401.
- Prune through the new expiry logic (`prune-uploader-queue-dec15.ts`, run under `repo capacity run --memory=1500`): `before 3946`, pass 1 `{"dropped":2912,"failed":10,"deferred":1032}` queue 1024; passes 2 and 3 `deferred:1024` queue 1024, no queue write; gate file `denied attempts 1`.
- Tests (`repo test-file`): gate corpus + zero-write + bound tests 3 pass; uploader suite 15 pass; fleet suite 20 pass.

## Tests

- `📤️uploader/🚧️gate/🧪️tests/🔣️.json`: language-agnostic corpus (doubling to the denied cap, in-window refusal is a no-op, down cap, signature change resets, latest reason decides). Verified by `🟦️.ts` (implementation, plus schema validation of every gate) and independently by `🐍️.py` (closed-form formula).
- `🟦️.ts` (gate): three drain passes with 60 queued jobs under denial leave every file (size, mtime, ctime) and the directory untouched and count one refusal; the next window doubles; producers see the denial and another credential does not; over-age jobs expire and a 1,037-job queue is cut to 1,024 with offers shed first.
- Updated `📤️uploader/🧪️tests/🟦️.ts` (denied job stays byte for byte) and `🧪️tests/🟦️.ts` (no `deferredBy`).
