# Graph planning performance: where the time and memory go, and what changed

Ticket `26/11/26/GET-BIM-PLUGIN-WORKING-END-TO-END`. Host was memory-starved: no graph run was started; all numbers come from existing logs, the sealed memos under `.cache/b/g/m/selected` and unit-scale runs.

## 1. Measurements

### Log evidence (`🗑️generated/dec6-react-build.log`, 6981 lines)
- Capacity first: the slice read queued 22 s for a 2703 MB request (granted 2086 MB), later 617 MB and 355 MB requests wait 20 to 28 s each (`waiting for a host capacity decision`). A grant that is sized from the previous measured peak is the reservation; it only shrinks when the measured peak shrinks.
- Cold owners: `scanning the owners (22 ... 173459 distinct source observations) (126 completed owner checks) ... (14 restored owner checkpoints) (0 memoized, 112 discovered)`. The observation count of the closure equals the tree (173 k), the memo grows 21 504 -> 148 040 -> 543 407 verified rows over attempts, and attempt N restores only 14 to 72 owner checkpoints, so most owners are re-discovered.
- The target reaches 1143 projects (budget 1000): 591 of them admitted through `semio-hub-bim-component`, 305 through `os-node-graph-rs`.

### Anatomy of the persisted memo (largest sealed scope, `fc769167...admission.json`, 176 246 606 bytes)
| part | bytes | share | content |
| --- | --- | --- | --- |
| header, `files`, `observedFiles` | 12.7 MB | 7% | path tables |
| observation rows | 87 MB | 49% | 309 161 rows: lstat 116 k, readdir 106 k, exists 19 k, global 17 k, resolve 15 k, analysis 13 k, file 5 k |
| owner entries (635) | 76 MB | 43% | facts + row numbers |
| of which owner `print` | 51.5 MB (facts 51.48 MB) | 29% | 202 targets, 89 of them with a ~3720 element `inputs` list |

Findings:
1. 72% of all observation rows are filesystem rows (lstat + readdir). They re-derive what the closure-scoped file inventory (`🧭️slice-inventory`, journal-cursor based) already knows. This is the largest structural remainder (section 4).
2. One owner (`print`) is 29% of the file: its 89 `build-*` targets each carry the expansion of the `repo` script closure as `inputs` (3719..3723 paths; 3706 of them identical across all 89, 3817 distinct overall). Equal in content but not equal as a whole, so whole-list dedupe finds nothing (measured: 0 shared) and the strings were the only thing the existing in-heap `string-sharing` could reuse. On disk, in the page file, in the owner checkpoint and in every JSON parse the list exists 89 times.

### Unit-scale measurement on the real `print` facts (`measure.ts` in the session scratchpad, bun 1.4.2)
| | plain | shared chunks |
| --- | --- | --- |
| facts text | 39 452 793 chars | 1 041 634 chars (38x smaller) |
| `JSON.parse` + decode | 42 ms (25 to 47) | 7 ms |
| encode | 60 to 100 ms (`JSON.stringify`) | 669 ms once per entry (stringify of 331 k elements + chunk hashing) |
| round trip equal | | yes (`JSON.stringify(decoded) === plain`) |
190 distinct chunks, 8 286 chunk references, 331 264 slots.

## 2. Design

Content-defined chunk table for owner facts (`🕸️graph/📥️load/🫙️shared-lists`, schema-free envelope, one codec for three persistence paths):
- Every array of >= 64 elements is cut into chunks: a cut falls after an element whose FNV hash masks to 0 (min 8, max 128 elements), so an added or removed path moves only the chunk it sits in (insertion-stable, unlike fixed windows).
- Each distinct chunk (sha1 of its element JSON) is written once into `\u0000chunks`; the array becomes `{"\u0000ref":[chunk numbers]}` inside `\u0000facts`. Facts without a repeated chunk stay plain `JSON.stringify` text, so old and new files read through the one decoder. Facts using a NUL-leading key are wrapped `\u0000raw` and never rewritten (no ambiguity).
- Decode makes a fresh array per reference (flat chunks are element-copied, object chunks deep-copied), so no consumer can alias another target's list; strings keep the parse's single instance.
- Also respects the memory accounting: the resident-character charge of a paged entry is `text.length + expanded slots`, so the budget does not undercount the heap a decoded entry takes.

## 3. Changes (all additive; no format migration, memos of another admission format are misses already)
- New `🫙️shared-lists/🟦️.ts` (`encodeSharedListsV1`, `decodeSharedListsV1`, `parseSharedListsV1`) + `🧪️tests/🟦️.ts` (9 laws: identical lists, near-identical lists, plain stays plain, object/nested lists, per-occurrence ownership, reserved keys, passthrough, malformed refs, timing).
- `📚️owner-facts-pages`: `admit` encodes, `read` decodes; `text()` (copied verbatim into the memo by `writeAdmissionMemoV1`) is therefore the compact text. Test added: pages + memo write + `readAdmissionMemoV1` + `ownersOfAdmissionMemoV1` round trip, page bytes and memo size under a tenth.
- `🧠️admission-memo`: `ownersOfAdmissionMemoV1` decodes owner facts (serves the main read and `🌱️sibling-seed`).
- `💾️owner-checkpoint`: `boundedFacts` encodes (size bound now on the encoded text, so giants that used to refuse `maximumPackBytes` fit), `read` decodes before the owner-facts schema check. Test added (80 targets x 3000 inputs: record under a tenth, served equal).
- Expected effect on the measured scope: memo 176 MB -> ~126 MB (print 51.5 -> ~1.3 MB), print checkpoint record 51 MB -> ~1 MB, parse of that owner 42 -> 7 ms, page file and resident budget proportionally.

## 4. Tests run
Run with the managed bun directly (`.cache/b/t/m/bun/.../bun test ./...`) because `repo test-file` currently fails for me with `Unexpected error: exact managed workspace Source binding required` (dependency generations bound to another root; see shared-worktree README, `repo dependencies sync --all`; infra agent area). Pass: shared-lists 9, owner-facts-pages 9, owner-checkpoint 14, admission-memo 17 + bounded-publish 3 + bounded-read 1, string-sharing 2, load/inventory 11, membership-follow 6, discovery-round 2. `🪶️slice-memory` produced no result within 250 s on this host (not run to completion). Fleet run and sealed-snapshot promotion are NOT done (blocked by the binding error).

## 5. Not done, ranked by expected gain (design only)
1. Serve filesystem rows (72% of rows, 87 MB of the memo, 173 k observations) from the closure inventory instead of per-owner `lstat`/`readdir` rows: an owner's rows reference an inventory generation (journal cursor + area digest) rather than repeating stamps; hold only owners whose area digest changed (the vouch already carries the cursor). This is what makes a warm single-plugin slice seconds, and removes the 173 k observation sweep.
2. Plan reservation: the 2703 MB / 5393 to 6526 MB figures are measured prior peaks (`slice load measured N MB`). With 1 and the chunk codec the next measured peaks drop; add a closure-size term (reserve by projects in the closure, not the whole-tree peak) once measured peaks are available.
3. Admit graph-farm children before they start and size claims up (infra agent, section 4 of its report).
4. Encode cost: 669 ms for print; chunk hashing could reuse the per-string hash already computed by the string-sharing table.

## 6. Update after the launcher was reinstalled

- Fleet (`repo test-file`): shared-lists and owner-facts-pages suites pass (exit 0, 9 pass reported, snapshot `3a048cff1fdf`). A second fleet batch (closure-booking, booking, owner-checkpoint, admission-memo) hit the 590 s client timeout while queued behind capacity (`graph-perf-tf-2.log`, exit 124); those suites pass with the managed bun directly (booking 8, closure-booking 2, owner-checkpoint 14, admission-memo 17).
- New: `sliceClosureMegabytesV1` (`🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧱️limit`), policy `sliceHostElasticity.closureBaseMegabytes=512`, `megabytesPerProject=4`, used by the slice pool for a never-measured scope when `request.closureProjects` is given (else the flat 4096 MB). 1143 projects book 5084 MB, a closure of 40 books the 1536 MB floor. Test `🏡️resident/🧪️tests/📏️closure-booking` (JSON vectors + Python oracle). Not wired: nothing yet sets `closureProjects` (needs the closure size from the sealed graph / inventory at request time); the 4 MB per project rate is calibrated on pre-codec peaks.
- NOT done: promotion (`SEMIO_REPO_SEAL=promote`) and the warm single-plugin (bim) measurement of time and peak memory. Both need a real graph run; the host is starved (capacity gate: -1 to -2.8 GB spare, test-file waits of 90+ s) and the last dry run was killed after 70 minutes, so I did not start one. No warm numbers exist yet; the 7 ms / 38x figures in section 1 are the only measurements.
- NOT done: serving lstat/readdir rows from the closure inventory. It changes what the owner vouch and the memo prove (rows would reference an inventory generation instead of carrying stamps), touches the consistency proof of every read, and cannot be validated without graph runs; design in section 5.1 stands.

## 7. Convergence under the live-replicated tree (evidence from `infra-activate-react4.log`, 995 lines)

Finding: the premise "the scan chases live changes" is not supported; the slice already plans against one captured cut.
- The run log says "The project graph is read from this snapshot" (183 315 files, digest `0d4428119b66`, 3 rounds, 19.6 s). The slice load takes `options.sourceRoot` (the held snapshot), reads with `immutable:true` and an `immutableJournalFeedV1(sourceRoot)` feed that vouches every owner as unchanged. Replication cannot move files under it.
- The rise of "distinct source observations" 158 710 -> 211 416 is closure discovery: the counter is per worker and resets (33, 1, 1022 ...) at every restart, and the closure admits 1147 owners whose areas are read once each (sealed memo of that scope: 309 k distinct rows). It is progress, not drift.
- What actually prevents convergence (counts of progress lines): the slice worker "was ended from outside" 334 times and "stopped externally" 71 times (warden kills under memory pressure, before the shared-floor fix), and 207 recycle handovers (`handover 1 of 3` 63, `2 of 3` 143, `3 of 3` 1): on a 16 GB host the recycle threshold is `max(768, 10% of 16384) = 1638 MB` of live heap and the worker reaches 1646 to 1954 MB. Every restart reseeds the memo (21 568 -> 1.38 M verified rows) and repeats the owner pass, so the progress counters begin again. The "above the 2048 MB threshold" text in that message prints the unscaled policy maximum, not the scaled 1638 MB limit (message-field mix-up in `host-slice-owners-recycled`, not changed here).
- Therefore the lever is the live heap of the worker, i.e. what section 5.1 removes: 72% of the observation rows are lstat/readdir rows held per owner. Served from the closure inventory (one area record per project instead of one row per entry per owner) the heap would stay under the 1638 MB boundary and no handover would restart the pass. NOT implemented: it changes what the owner vouch and the memo prove for every read, and cannot be validated without repeated graph runs, which this starved host cannot give (and a second planning run would compete with the activation that is in `graph.host.plan` now).

Done in this round
- `request.closureProjects` wired: `slice-pool` books a never-measured scope by `sliceClosureMegabytesV1` from `request.closureProjects`, else from the closure size the pool itself recorded when a load of that scope completed (`closureSizes`, from `graph.projects` of the `done` message, per service lifetime). A client that knows the reach (sealed graph) can pass the count in the plan frame; none does yet, so only repeat scopes of a running service benefit.
- Tests: booking 8, closure-booking 2, grant-growth 13 pass (managed bun).

Not done: promotion and the warm bim measurement (both need a graph run on the starved host while the activation owns the graph service).

## 8. Recycle convergence (implemented) and inventory-served rows (not implemented)

Recycle (`🧠️memory/♻️recycle`, `🏡️resident/🏗️composition/🌐️host/👷️slice-pool`)
- Progress already survives a handover: the worker flushes its owner checkpoints at the pass boundary (`createOwnerRecycleV1({flush})`), the next worker restores them (log: 90 restored of 155 completed) and the state carries recycles, round, passes, owners and heap. The loop risk was only the limit: a fixed scaled share (1638 MB on 16 GB) below the need, so each worker ended just above it.
- New: the threshold is `max(host share, min(ceil(need * 125%), ceiling))`, with `need` = the heap that ended the previous worker (carried in the state, plus `measuredMegabytes` when the caller has one for the scope) and `ceiling` = 70% of the admission grant of this worker (`grantHeapShareBasisPoints`), or 25% of the host without a grant (`hostCeilingBasisPoints`). The pool passes `reservation.megabytes` as the grant. A scope that needs 1954 MB therefore recycles once (limit 2443 MB afterwards); a need above the grant ceiling is bounded by `maximumRecycles` (3) and the futile rule as before.
- The state now carries `limitMegabytes`; the handover notice prints the scaled limit (it printed the policy maximum 2048 before). The old pool test that pinned the wrong limit now pins `sliceRecycleHeapMegabytesV1(16384)` = 1638.
- Tests: `🧠️memory/♻️recycle/🧪️tests` 9 pass (new: need-driven threshold vectors, simulation "need 2000 or 1954 finishes after exactly one handover, 1000 after none, a growing need stays within 3 handovers", message law); `🏡️resident/🧪️tests/♻️recycle` 3 pass; restart 11, booking 8, closure-booking 2 (managed bun). Fleet run of the three suites queued (`graph-perf-tf-3.log`).

Inventory-served lstat/readdir rows: NOT implemented, deliberately. Findings that shape the design:
- A row's path is lane-absolute (`/Users/ueli/.l/3f08/s/repo-5/...`) and rebased between roots by `rebaseBetweenRootsV1`; the facts hold `ctimeMs` and `ino` of the lane file, which the snapshot manifest (path, size, digest) does not carry. Deriving lstat facts from the cut therefore needs the lane stamp table (per area `directories`/`members` of `🧭️slice-inventory` extended with ino/ctime) and a rule that an owner record names `inventory:<cut digest>` instead of rows; the vouch must then prove "cut digest equals the digest the record was derived from" (immutable cut, so equality is the whole proof) and rows are rematerialised lazily only for the 5 to 28% of rows that are not fs rows.
- That changes the proof layer of every graph read (vouch, memo observation digest, checkpoint row table, `rowsForgottenV1` invalidation by path). A wrong rematerialisation would silently serve a stale plan, so it needs the oracle (SQLite over the lane stamp table) and invalidation vectors first; I did not ship it unvalidated. With the recycle limit fixed, the heap no longer causes repeated cold passes, which was the reason to do it first.
- Not promoted and warm bim slice not yet measured: the activation (`repo run-many ... norm-din4108 ... build`, pid 11004 chain, graph service) is still planning, and it just handed over at 1665 MB.

## 9. Inventory-served rows: what the data showed, and what was built instead

Measured on real memos (`.cache/b/g/m/selected`, 126 MB and 176 MB scopes):
- The lstat/readdir rows carry almost no facts: 106 245 of 116 k lstat facts are the string `"directory"`, 10 k `"file"`, 168 `"!ENOENT"`; a readdir fact is the 64-hex digest of the listing. File stamps (size, mtime, ctime, ino, sha256) live only in the 5 k `file` rows. So the weight of these rows is the path text (lane-absolute, emoji, 110 to 140 bytes), not the facts; deriving them from a stamp table would not remove the per-owner proof, it would repeat the same paths.
- The memo already stores each distinct row once (owners hold row numbers) and the worker holds them packed; fs rows are not the live-heap hog (that is the owner facts and analysis rows), they are 49% of the memo bytes (87 MB of 176 MB for observations).

Built (lossless, proof layer untouched): `🕸️graph/📥️load/📍️path-table` is the directory inventory of a memo. The memo file carries one table of directories (`[parent, name]`, each directory once) and stores every plain absolute path row (`kind`, `path`, `fact` in that order, any kind: lstat, readdir, exists, file, ...) as `[kind, directory, name, fact]`. The reader (`readAdmissionMemoV1`) rebuilds the row object, so the observed digest, the packed row store, the owner vouch, `rowsForgottenV1` and every invalidation see exactly the rows they saw before; a damaged table is a miss.
- Sizes: observation section of the 126 MB memo 87.3 MB -> 39.9 MB in a Python prototype (-54%); real memos through the real writer: 8.25 -> 5.56 MB (-33%) and 19.9 -> 15.8 MB (-21%), same `observedDigest` and identical row texts, read time unchanged (149 -> 126 ms, 295 -> 270 ms).
- Tests (`📍️path-table/🧪️tests`, 7): JSON vectors (root, emoji, NUL, quotes, trailing and double slash, relative and Windows paths, key order, missing and null facts, extra keys) read back with identical JSON text; independent Python implementation (`🐍️.py`) equal on table text, stored rows and decoded rows; damaged and non-tree tables refused; memo round trip with the same observed digest; invalidation by every forgotten path and parent directory fires identically on observed and decoded rows (`rowsForgottenV1`, row by row and per memo); a recorded real memo (smallest of 2 to 40 MB under `.cache`) rewritten and read back with the same digest and same rows. The memo suites were updated: the old law "bytes equal `JSON.stringify(memo)`" became "decoded rows equal the memo, file smaller"; the Python oracle of bounded-publish decodes the table.
- Not done, and why: serving rows from the shared per-cut stamp inventory instead of storing them per memo. The vouch of an immutable cut already needs no rows (`immutableJournalFeedV1`), and across cuts an owner is valid only if each path row still holds; replacing rows by area digests would drop that per-path proof (a directory stamp does not prove a file's size/mtime/sha256). Byte-identical plans and per-path invalidation are therefore kept by keeping the rows and removing their redundancy.

## 10. Promotion and the warm bim measurement (attempt)

- Promoted: sealed snapshot `c76209dc8baf` (`graph-perf-promote-1.log`), after fleet runs `graph-perf-tf-3` (recycle 9, resident recycle 3, closure-booking 2: green) and `graph-perf-tf-4` (path-table 7, admission-memo 17, bounded-publish, shared-lists 9, owner-facts-pages: green; owner-checkpoint 1 failure: "A test reached the live repository store of the checkout .../repo-8" in the test "the selected writer publishes a pack that the next selected writer restores", a fleet-harness isolation refusal in a test that already uses `privateRepositoryWorkspaceV1`; the same file passes 14 of 14 with the managed bun and my edit does not touch store paths; not investigated further). The promoted snapshot includes the memo path table and shared lists as well as the recycle fix.
- Warm bim slice: NOT measured. `repo run @semio-tech/framework-os-dev:activate-bim-react-prototype --dry-run` (`graph-perf-warm-1.log`) never left the capacity queue and was ended by my 3000 s timeout (exit 124): "6553 MB requested ... the gate reports 0 MB available above the 3276 MB floor; 9 to 10 active grants, 4 to 5 queued requests". The client itself stayed at 428 MB RSS / 1.1 MB footprint. So the measured limit today is admission of the 6553 MB request (the learned peak of that scope, clamped to 40% of the host), not planning.
- Consequence for the target (< 1 GB, seconds): a warm slice cannot be shown while the booking of a known scope stays at its last measured cold peak. Next steps that need a quiet host: (1) re-learn the peak after a run that finishes with the new recycle limit and path table (the learned value is written only on a finished load, and none has finished since); (2) let the closure-size booking cap a learned peak when the previous load of the same scope carried over a warm memo (not implemented); (3) rerun this measurement on an idle host and record time and peak (`/usr/bin/time -l` plus `SEMIO_DIAGNOSTICS=timing`).

### 10.1 Warm booking, promotion 2 and service pickup

- Warm booking implemented: a scope with a known cold peak books its learned warm peak (memo restore plus delta) under the scope plus the `"\u0000warm"` suffix. The learned store is read exactly (`exact=true`), so a warm read never falls back to the cold peak. Vectors and a Python oracle live in `🏡️resident/🧪️tests/🔥️warm-booking`. The fleet run `graph-perf-tf-5` was green.
- Promotion 2 landed as sealed snapshot `fb301e689bb9` at about 03:43:40.
- Service pickup: the graph service for activation run 8 (pid 78942) started at 03:34:19, before the promotion. It carries the recycle fix (`c76209dc8baf`) but not warm booking. The infra agent (a677eec6b400fb56e) was told, and it will restart the service after run 8's plan completes, without my intervention.
- Warm measurement: pending. Run 8's plan was still waiting on the graph service at 03:45. The measurement will be taken with `run_in_background` after the plan completes and the service restarts, so that warm booking is active.

### 10.2 Replacement booking and durable handover (run 9, `infra-activate-react9.log`)

Evidence: run 9 recycled repeatedly. The replacement grant was 1863 MB, so the heap cap at 70 % of the grant was about 1.3 GB, below the roughly 2 GB the worker needs. The first recycled worker also wrote its partial peak into the learned warm scope, so the next booking was too low. The log shows 14 restored checkpoints after the first handover and still 14 after the second, so the one owner the second worker discovered (the heavy one) was not carried.

Changes:
- `sliceRecycleReplacementV1` (`🧠️memory/♻️recycle/🟨️.mjs`): a replacement books at least `ceil(heap * 12500 / 7000)` MB, where `heap` is the heap that ended its predecessor. Its booking is never warm. The pool uses the cold learned peak and the floor as `retryFloor`, so a smaller grant is refused instead of accepted. Vectors: `🏡️resident/🧪️tests/🔁️replacement-booking` with a Python oracle.
- The pool no longer learns a peak from a worker that ended with `slice-recycle`, because its partial peak is a lower bound, not the need. The replacement learns under the cold scope.
- Durable handover: `ownerCheckpoint.flush()` returns whether every finished owner is durable. An owner too large for the pack, an unencodable record or an evicted record counts as lost. `createOwnerRecycleV1` refuses a handover while a finished owner is not durable, because the fresh worker would observe it again with the same heap. Tests: owner-recycle (refusal and later handover) and owner-checkpoint (`flush` answers false after an oversized owner).
- Service pickup: both fixes live in the resident pool (`slice-pool`) and the worker, so the graph service needs a restart to pick them up.

### 10.3 Shrink instead of wait, checkpoint survival, test status (run 11)

- `sliceShrinkVerdictV1` (`🧱️limit/🟨️.mjs`): when a worker's measured need (with the 115 % booking margin) is above what the host can ever give tracked work (`min(hostCap 40 %, host - 2048 MB reserve)`, about 6.5 GB on a 16 GB host), the grant growth is no longer parked and waited for. The worker ends with `plan-grant-unfundable` and a `shrinkLevel`, one cut level per doubling the need is over. The existing cut ladder then restarts the read with fewer projects at once and a narrower owner wave. The re-admission is booked at the shrunk need (`need / 2^levels`), not at the full peak the host can never give. The infra agent's typed "growth exceeds host" verdict can replace the local check by feeding the same `shrinkLevel`. Vectors and oracle: `🏡️resident/🧪️tests/📉️shrink-verdict`. The existing pool test "a load cut twice" now expects the shrunk booking.
- Checkpoint survival: the owner checkpoint saves and flushes every finished owner synchronously, and 80 owners (more than one pack of 32 records) are all restored by the next worker (new test in the owner-checkpoint suite). What a restart can still lose is the owner in flight and an owner the checkpoint cannot hold; `flush()` now says so, and a recycle handover is refused while it is not durable.
- Test status: the fleet (`repo test-file`) could not admit tf-7 and tf-8: the 300 s capacity wait expired while the host had about 3 GB free against a 3.3 GB floor (the BIM activation, a graph-plan and another test-file held the memory). The same suites were run with the managed bun and pass: replacement-booking 3, shrink-verdict 1, recycle 3, warm-booking 2, closure-booking, owner-recycle 16, grant-growth 15, owner-checkpoint 15 of 16. The 16th (real-repository publication of the selected writer) hit its deadline on the starved host and passed in the fleet run tf-6 earlier.

### 10.4 Promotion 661c79dcc315, run 15 evidence and what run 16 must show
- Promotion needed 7 attempts, not because of the code: attempts 1-2 were refused as "tests-not-run" because the 11 candidates were staged from different reads of a tree that peers edit (incoherent captures). The structural fix is one read generation (`createNxAuthorizerReadSessionV1`: first read of each file, first listing, first path kind) for all 11 candidates, with the restage loop removed and incoherence kept as a typed invariant. Attempt 5 ran out of its own `timeout` wrapper while queued for memory (the wrapper is gone), attempt 6 was green but a peer moved the pointer, attempt 7 sealed.
- Run 15: the restart loop (same cut, 0 checkpoints restored, pool SIGCONT fighting the warden) is explained and fixed in `bounded-heap-slice-design.md` 4.8 and the owner-checkpoint investigation; the warm bim measurement for section 10.1 still waits for a graph read that reports its peak.
- Run 16 acceptance: counters `checkpointWrittenFlushes` > 0 after the first kill, owners restored by the replacement > 0, a cut level lower after the second kill, no warden/pool signal fight in `warden.log`.
- Pointer race: when a peer moves the pointer during verification the commit compares the peer's changed files with the tested tree (`sealedPeerChangesV1`); subsumed or outside changes are rebased without a new run (`rebased` notice), intersecting ones are refused with the typed `moved` reason `intersects`. Staged, lands after run 16's graph plan.

### 10.5 Ready scripts and the likely next blocker after the slice read (review before run 17's plan completes)
Scripts, in `scratch/bounded/`, no timeout wrapper, output into `🗑️generated/`:
- `warm-bim.sh`: runs `repo run @semio-tech/framework-os-dev:activate-bim-react-prototype --dry-run` twice under `/usr/bin/time -l` (cold, then warm), writes `warm-bim.log`, prints the markers, `maximum resident set size`, `peak memory footprint`, `[slice-release]` and `[owner-checkpoint]` lines. Fills section 10's warm measurement.
- `heap-limit-probe.sh`: the `🔭️owners` probe (6 owners, stride 40) at `BUN_JSC_forceRAMSize` 1, 2, 3 and 4 GiB, nice 10, one process at a time, into `heap-limit.log`. Reads the baseline, the heap after each owner and the released heap per limit, which says how far the collector keeps the series below the limit.
Review of the path after the slice read (static, nothing measured because run 16 never left admission):
1. **Assembly peak (most likely next blocker).** Spill and columnar witnesses reduce the read phase, but the end-of-read assembly still materializes every project node it reads, so its peak is O(closure) (section 4.5/4.7 of `bounded-heap-slice-design.md`); the planned limit is about 6.5 GB on this 16 GB host, and the assembled closure graph alone is 100 to 220 MB loaded plus the project nodes. If the plan guard holds or the service is killed there, the signal is `host-graph-plan-held` or a service exit with `[slice-release]` showing the last slice well below the limit.
2. **Streaming save.** The save still retains about 400 MB of garbage while writing (per-chunk text, toJSON arrays, brotli buffers); it only matters when assembly leaves less than that of headroom under the plan limit.
3. **No fix is pre-staged on purpose.** Streaming assembly needs a consumer change in the live tree and a measured peak to justify it; staging it blind while run 17 reads the same tree would risk its seal. The warm-bim script plus the `[slice-release]` and plan-held lines of run 17 give that measurement; if the peak is the blocker, the next step is step 5 of the plan (streaming assembly over the spilled nodes), then incremental hashing in the save.
