# Worker graph read: `Unknown admitted build target` for the play component passes

Date 2026-12-19 (14:00 to 14:40 CET). Subject: every `repo fleet run --on=any run --exclude-dependencies @semio-tech/semio-tech-play:component-pass-<name>` failed in the worker graph read with `Build owner @semio-tech/semio-tech-play cannot be inferred ... Unknown admitted build target`.

## 1. Root cause: not the graph code, the worker's replica holds an older `project.json`

The graph code is correct. The error text appears twice in the source: the closure (`closeBuildOwnerAdmissionV1`, `🕸️graph/🚪️admission/🟦️.ts`, the check after `observe`) and the owner discovery (`🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs`, `selected=...throw Error("Unknown admitted build target: ...")`). The worker trace comes from the discovery (frames `observeOwnerWithRetryV1` -> `observeOwnerFactsMemoizedV1` -> `askOwnerHalvesV1`): `json.targets` is `{...nativeDeclarations, ...declaration.targets, ...}` read from `📋️project.json` on the worker's disk, so the file the worker reads has no pass targets. Not a memo, a checkpoint, an allowlist of the direct mode or the `dependsOn` closure: the observation memo key contains the question (targets, inputs) and the rows it rests on (digest of the manifest), so a changed manifest cannot be answered from an old memo.

Evidence (read through `repo fleet mesh call <worker> read --input={"paths":[...]}`, which returns bytes, mtime and sha256 of the file on that worker):

| machine | `🏢️semio-tech/🎡️play/📋️project.json` | targets | passes |
|---|---|---|---|
| requester (HEAD `1495e8a`, HEAD~1) | 108 847 bytes, sha256 `250dbafeb670...` | 56 | 28 |
| g1-m02 | 108 847 bytes, `250dbafeb670...` | 56 | 28 |
| g1-m03, m07, m11, m13, m14, m15 | 41 202 bytes, `4c64294b83c4...` (identical to the file of commit `a414835` = HEAD~2, before the restructure of 12-18 07:06) | 26 | 0 |

So 6 of 7 candidate workers hold the play manifest of one day ago, and every pass dispatched to them must fail exactly this way; g1-m02 is the only one with the current file (and it was the one that mostly answered `no-idle-machine`). The worker's file mtimes differ per machine (11:47 to 12:21 today), i.e. each worker wrote the old content itself.

Why the cut check did not catch it: the worker waits until its replica cut covers the requester's cut and, for an overlay, until every overlay base digest matches. A `run` request has no overlay, so no file content is compared. The replicas report themselves in sync: `attest.json` of g1-m14 and g1-m11 has `sync: true`, `unappliable: 0`, the same g1-server cursor (segment 1485, 116 906 bytes) as the requester, and `queue: 0`. Their `manifestDigest` is `2f08440be213beb0` on m03/m07/m11/m14/m15 versus `768a7fff45eb39bc` on the requester (379 869 versus 379 871 rows): the replicas agree among themselves and differ from the origin in at least two rows, one being this manifest (also `package.json` differs on m14 among 9 files sampled from commit `eb2e735`). That is a replica convergence defect (a content the cursors claim is applied but the disk does not hold); it is a separate defect of the replica daemon and is NOT fixed here (needs a daemon-side investigation of the apply of the 12-18 04:05 write of that file; the origin shows `manifestRows` 379 871).

## 2. Fix in the remote operation protocol: content pins (schema-first)

The requester now binds a `run` request to the exact content of the files its worker graph read depends on, so a worker with a stale manifest refuses typed and retryable (`base`, reason `input-differs`: the scheduler tries the next worker) instead of failing for good deep in the graph read.

- Schema `🛰️remote-operation/🧬️schema/🔣️.json`: `Request.pins` (1..64 items, unique, `{path, sha256}`), definition `Pin`, `Policy.pins {operations, maximum}`, policy value `pins: {operations: ["run"], maximum: 64}`.
- Policy `📐️policy/🟦️.ts`: `RemotePinV1`, `remotePinsWantedV1`, request type with `pins`.
- `📌️pins/🟦️.ts` (new): `remotePinnedOwnerV1` (the owner of `project:target[:configuration]` = longest owner-name prefix cut at a colon, names may contain `:`) and `remotePinsOfV1(root, operation, args)`: sha256 of `📋️build-owners.json` plus the manifest of every named owner; no pin for unlisted operations, unknown owners, unreadable files (never throws).
- Client `🔌️client/🟦️.ts`: attaches the pins, except for paths of the overlay (those keep their overlay base).
- Worker `👷️worker/🟦️.ts`: the pins join the overlay bases of `awaitCheckoutRevisionV1` (waits for the replica, then refuses `input-differs` with the differing paths).
- Tests `🧪️tests/📌️pins/`: vectors `pins.json`, independent Python oracle `pins.py` (hashlib, own owner resolution), `pins.test.ts` (5 tests, pass): oracle equality, expected paths, owner prefix rules, unreadable files, schema accept/refuse, worker refuses on other/absent content and runs on equal content.
- Other failures in `🧪️tests` (16 of 43) are not from this change: `Policy.fallback` now requires `variable` (the policy value lacks it, another change in progress), test doubles without `namedSetup` (`not-ready: no setup observation`), missing `SEMIO_TEST_ARTIFACT_DIR`.

Effect on the fan-out: with the new code on the workers, m03/m07/m11/m13/m14/m15 refuse a pass with `declined (refused; fault: base)` until their replica holds the manifest; only workers that hold it (today m02) execute it. It does not make the stale workers current.

## 3. What is still needed

1. Replica: find why 6 workers hold the old manifest while reporting `sync` (compare the `manifestDigest` of the origins; a drift audit on the origin only checks the origin). Restarting the replica daemon of one worker or `repo fleet mesh call <worker> rebaseline` is the first experiment (not done: it rewrites a worker tree).
2. Workers have to run the schema with `pins` before a `run` is dispatched (a request with an unknown field is `refused-argument`, a final fault): implementation refresh (`repo fleet collect --all --what=implementation`, then `--what=implementation-refresh`, see worker-implementation-refresh.md).
3. Verification on a worker that gets past the graph read: see section 4.

## 4. Status of promotion and verification (not complete)

- Promotion `SEMIO_REPO_SEAL=promote repo doctor --only=tools --language=en` ran 4 min 58 s and ended `Not promoted: the commit found no promotion lock within the lock wait; no pointer moved` (the lock is held by another agent's promotion; log `🗑️generated/promote-pins.log`). The requester path (`repo fleet run`) uses the live-tree snapshot per command, so it sends `pins` already; the worker side needs the promoted + refreshed implementation.
- Verified on the live fleet: the stale manifests above (reads on m02, m03, m07, m11, m13, m14, m15) and that the queue logs of 13:21 to 13:22 UTC (m03, metal and sourcing-module-windows) still fail with the same text. NOT verified: that a pass gets past the graph read on a worker. No worker holds the new schema yet, and only g1-m02 holds the current manifest.
- Next, in order: (1) repeat the promotion when the lock is free; (2) `repo fleet collect --all --what=implementation` then `--what=implementation-refresh`; (3) converge the replicas (section 1) or wait for g1-m02; (4) `repo fleet run --on=g1-m02 run --exclude-dependencies @semio-tech/semio-tech-play:component-pass-process-extension-wood` and read the first lines for `Planning` / compiling.
