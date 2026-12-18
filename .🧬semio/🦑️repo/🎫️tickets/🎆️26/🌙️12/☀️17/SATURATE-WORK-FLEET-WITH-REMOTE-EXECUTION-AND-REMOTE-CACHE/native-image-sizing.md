# Native image sizing on 256 GB workers (2026-12-18 02:55 CET)

Sources: `m08-m12-m16-m17-readiness.md`, `m12-m16-m17-storage-faults.md`, the store of `g1-m12` (`ready.json`, `partitions.json`, `collect-last.json`), the code named below. The ready logs that carried the literal `needs 96.1 GiB free` line are gone from the store, so cause 1 is read from the code path and proven by the new tests, not from a log line.

## Root causes

1. **An unborn `r` asks for the declared 96 GiB** (`maximumPhysicalBytes` 103 080 263 680, plus the 64 MiB initial extent gives the printed 96.1 GiB). Three defects add up:
   - `hostFreeForSizingV1` (`📦️budget/📐️elastic/🟦️.ts`) measured `statfs(dirname(<image>))` without `nearest`. While `.cache/b` does not exist yet, which is exactly when every unborn image is sized (first open of a fresh or reset checkout), the free bytes were "unknown" and `pinnedCapacityV1` answered `return host?...:born`, the declaration. The budget is resolved once at command start, so `o` (2 GiB declared, fits any host) was born with its declaration and `r` kept 96 GiB.
   - `pinnedCapacityV1` scaled only partitions with a `hostSharePercent` (`r`, `d`). `t`, `g`, `p`, `s`, `o`, `n` and the compiler parent were never scaled: `if(...||hostSharePercent===undefined)return born`.
   - Even a scaled size is `max(share, need)` (24 GiB for `r`), and nothing cut it to what the host can hold. `hdiutil resize` refuses any size beyond the free bytes of the volume although the backing is sparse (`nativeImageSparseAdmissionBytesV1 = capacity + initial`, enforced in `captureNativeImageBodyCommandV1`, `action==="create"`), so a 13 to 16 GB host was refused at creation, after its siblings were already begun.
   - The up-front refusal `requireRepositoryPartitionFitsHostV1` existed but ran only in the process-matrix readiness (`volumes()`); `openRepositoryCachePartitionV1` never called it (the test `persistent-opening.test.ts` already expected `["custody","fit"]`). It also ignored the initial extent and judged one partition at a time.
   - Contributing, not provable from the store: m12 was not adopted after the `hostSharePercent` edit of 22:34 and ran an older closure.
2. **The commitment floor (about 100 GB) is not host independent, it is uncapped.** `repositoryHostFloorBytesV1 = max(16 GiB, 10 percent of the volume)` is 23.4 GB on a 233 GB Mini and 99.4 GB on the 1 TB `g1-server` (fixture row `large-disk-takes-percent`, 994 284 929 024 gives 99 428 492 903, the printed 99.5 GB). The image reserve (`nativeImageCommitmentReserveBytesV1`, 8 percent) had the same shape (about 80 GB on 1 TB). On top, the host ledger charged a sparse image at its full declaration: `withDarwinHostCommitmentV1` reserved the 16 GiB (17.2 GB) of the compiler parent although a fresh sparse image promises only its 4 GiB growth reserve, the unit the image ledger already uses (`nativeImageCommitmentRequestCostBytesV1`). 47.6 GB free minus a 99.5 GB floor can never admit anything.
3. **The aborted birth leaves `o`**: the births are two-phase (backing, later receipt publication). When `r` is refused after `o` was begun, the command ends and `o/fixed.dmg` stays without receipt; only the mesh collector removes it, after its 15 min quiet window and at its 53 min cadence, and the dependencies stage trips over `lstat o/image.json` meanwhile.

## Fix

| Area | Change |
|---|---|
| Sizing | `hostFreeForSizingV1` uses `nearest:true`. New pure law `hostFitCapacityV1(capacity, hostFree)` = declaration cut to the free bytes less the initial extent (MiB aligned, at least 64 MiB). `pinnedCapacityV1` applies it to every unborn partition (share first where declared). Rust twin `host_fit_capacity`. |
| Up-front refusal | `requireImageFitsHostV1` requires need plus the initial extent. `requireRepositoryPartitionFitsHostV1` judges the opened partition and, while it is unborn, every other unborn partition with a need, so a host that cannot give `r` never births `o`, `d`, `p`. `openRepositoryCachePartitionV1` calls it in create mode before anything is created (existing-only opens for collection and status are unchanged). |
| Immediate cleanup | New `📥️opening/🏚️abandoned/🟦️.ts`: after a host-space failure of a birth (creation admission refusal, ENOSPC, EDQUOT, typed does-not-fit, also inside an aggregate) `openRepositoryCachePartitionAttemptV1` removes at once the folder this process itself brought forth, when it has no receipt and no mounted volume. A folder that existed before, a published image and a mounted volume are never touched. |
| Floor | `hostFloor.maximumBytes` 32 GiB (policy, schema, TS `repositoryHostFloorBytesV1`, Rust `host_floor_bytes`, Python oracle, fixtures): a tenth of the volume between 16 and 32 GiB. 233 GB host 23.4 GB, 1 TB host 34.4 GB. |
| Reserve | `reserveCeilingBytes` 32 GiB in the commitment protocol schema, `nativeImageCommitmentReserveBytesV1`, Python oracle, corpus. |
| Ledger | `hostCommitmentChargeBytesV1` (host-ledger): a reserved target charges `min(declared, 4 GiB)` in the projection, the append check and the retry check. 47.6 GB free on the 1 TB server now admits the 17.2 GB parent (13.2 GB room above the capped floor, charge 4.3 GB). |

Files (all below `🧰️framework/`):
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/`: `📐️elastic/🟦️.ts`, `📐️elastic/🦀️.rs`, `🟦️.ts`, `🔣️policy.json`, `🧬️schema/🔣️.json`, `🛡️floor/{🟦️.ts,🦀️.rs,🧬️schema/🔣️.json}`, `📥️opening/🟦️.ts`, `📥️opening/♻️reset/🟦️.ts`, `📥️opening/🏚️abandoned/🟦️.ts` (new).
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/`: `🟦️.ts`, `🧬️schema/🔣️.json`, `🌍️host-ledger/{🟦️.ts,📤️publication.ts}`; `🍎️host/🧮️commitment/🟦️.ts` (retry charge).
- Tests: `📦️budget/🧪️tests/host-fit.{test.ts,json,py}` (new: 256 GB with room, 256 GB with other promises held, 256 GB with 15 GiB free, 1 TB with 47.6 GB, 1 TB with 30 GB, 1 TB with 600 GB; Python oracle recomputes floor, reserve, sized `r`, refusal and parent admission), `📐️elastic/🧪️tests/📄️oracle.json` (`fit` rows) and `🦀️.rs`, `🛡️floor/🧪️tests/*` (rows 256 GB, 1 TB, cap below minimum, exact crossover), `🏚️abandoned/🧪️tests/{🟦️.ts,🔣️.json}` (new), `🧪️tests/host-share.test.ts` (now uses a private repository workspace, the live-store fence broke it), host-ledger `🧪️tests/{🔣️.json,🟦️.ts}` (sparse charge case), commitment `🧪️tests/{🔣️.json,🐍️.py,🟦️.ts}` (1 TB rows, ceiling), `existing-partitions.json` (policy embed).

## Verification

`repo test-file` on this machine (live tree, snapshot-bound):
- passed: `host-fit.test.ts` (3 tests, all 6 hosts equal the Python oracle: sized `r` 24 GiB / 24 GiB / 15.2 GiB / 24 GiB / 24 GiB / 32 GiB, refusal of `r` and of its sibling `o` only on the 15 GiB host, parent admitted 4 of 6), `host-share.test.ts`, `🛡️floor/🧪️tests/🟦️.ts` (7), `🏚️abandoned` (3), `receipt-read.test.ts`, host-ledger `capacity-diagnostic.test.ts`, the journal replay test with the 96 GiB sparse case.
- not verifiable here (managed tools `rust`, `uv`, `python` missing on this machine, reported as `NOT VERIFIED (no capable worker)`): the three Rust test files and the commitment TS test that calls its Python oracle. I ran the commitment oracle by hand: all 7 ceiling rows (including the two 1 TB rows) match the corpus.
- failing before and after, not mine: `persistent-opening.test.ts` (expects a `recover` route the opener no longer has), budget `🧪️tests/🟦️.ts` x3 (expects the message "requires a host-funded setup scope" and a fifth opener argument that exist nowhere in the source, another agent's pending edit), host-ledger `🧪️tests/🟦️.ts` x2 (`process.testing.capabilities-differ`, test envelope).
- `repo typecheck --no-importers` on the 13 touched TS files: all source files clean; two test typing errors (a JSON union in `host-share.test.ts`, a string literal in the abandoned-birth test) found and fixed, the three tests pass again afterwards (90 errors elsewhere in the program are other agents' and not counted).

## Delivery to m12

The replica closure contains the floor module and the policy (the ready sidecar judges disk with `repositoryHostFloorBytesV1`), so the digest moved. Self-check passed (96 modules, 52 schemas, 16 text catalogues). `seal-and-publish-mesh.ts` sealed and published `28422d53e96479101e47bf624541d35fe3c7e918abde8ccdecdcd7cb99437e7f`. CLI `repo fleet mesh call g1-m12 adopt <digest>` ok (3899 files), `restart-replica` ok (pid 10389 to 60362), `collect` ran.

## Does m12 get past native? No, not yet, and not because of the sizing

State at 02:50 CET: `ready.json` stage native 1/5, attempt 967, `waiting for command: not enough free memory (need 5120 MB ... short by 3 to 4 GB)`; the stage never reached image creation. Disk 11.7 to 12.4 GB free of 233 GB; `collect` freed 0.13 GB.
- The 256 GB host with 12 GB free cannot hold `r`: physical need is 24 GiB plus 64 MiB for the sparse creation, and the host floor is 23.4 GB. The new code refuses this at the first create-mode open, with the typed bilingual text, before `o` is born, and leaves nothing behind (case 3 of `host-fit.json` is this host). The loop of the collector is gone, the stage will fail fast and honest instead of birthing `o`.
- To pass native m12 needs about 50 GB free (24.1 GiB for `r`, floor 23.4 GB, margin) and 5 GB of memory for the command. The one big item is still the retired overlay volume `~/.lv` (31 GiB), held by pids 46157 bun, 59881 bun, 59912 semio-build-scheduler, 59915 rustc, 65533 semio-repo-watch, 94044 wasm-pack, 94911 cargo (`mesh.emergency-overlay-held`). I did not kill live processes. Once those end, `repo fleet mesh call g1-m12 collect` frees it (tier 0) and the stage proceeds.

## Open

- Verify the Rust twins (`host_floor_bytes`, `host_fit_capacity`) and the Python-backed commitment test on a worker that has the managed tools.
- The `hostSharePercent` of `r` (40 percent) and its need (24 GiB) are unchanged; with 233 GB hosts `d` (need 27.2 GB) is the next partition that does not fit below about 40 GB free.
- Sizes are computed from the live free bytes at each budget resolution; two resolutions at different free bytes before the first birth can disagree (pre-existing with `hostSharePercent`, now also for hostFit). Quantising the free bytes would remove it.
