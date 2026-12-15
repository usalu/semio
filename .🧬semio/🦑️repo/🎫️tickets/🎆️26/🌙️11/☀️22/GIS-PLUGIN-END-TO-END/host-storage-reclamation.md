# Host Storage Reclamation (2026-12-15)

## Situation
Host data volume had 5 GiB free of 228 GiB. Image cache disks `.cache/b/<x>/fixed.dmg` (d, g, l, n, o, p, r, t) share the host free space. `repo run @semio-tech/framework-os-mcp-rs:build --configuration=prototype` was refused with ELANEGROWTH (image r needs 6.3 GiB more).

## Measured causes
| Image | Host allocated | Used inside | Reclaimable | Result |
|---|---|---|---|---|
| dependencies (d) | 15.86 GiB | 13.59 GiB | 2.27 GiB | reclaimed by hand with the repo's own cycle: 16239 -> 14791 MiB |
| rust (r) | 44.4 GiB | 19.0 GiB | 25.4 GiB | NOT reclaimable now: a detached `fleet-upload` worker (pid 96411, cwd `.cache/b/r/m/u`, up 3 h) holds the image, and a foreign `cache gc --reclaim` loop holds shared leases. Never detached with a holder. |
| graph (g) | 1.97 GiB | 1.0 GiB | 1.0 GiB | skipped by design (`serving-store`) |

Online return (APFS sibling volume `semio-trim` mount/unmount, the `kick`) was tried on d and r with a 512 MiB canary: nothing came back on both (the canary even grew r by about 350 MiB until the next detach/attach). Only the offline detach + `diskutil image attach` cycle returns blocks on this host.

## Root causes and fixes
1. `cache gc` ignored machine-budget overage for quiet-custody areas whenever the volume's access times do not advance (the probe `cacheAtimeReliableV1` fails on these images): "Not tightening X to its quota share". Fix: the share is now enforced with a longer quiet time `quotaQuietBlindMs` (14 days, schema `runtime`), so only units unchanged for that long go, never a held unit. Law test rewritten with an independent Python model (blind 14 d vs. sighted 3 d).
2. Reclaim failures were reported by label only (`reclaim-failed`), hiding the cause (dependencies image failed during `repo cache gc --idle` and could not be diagnosed). Fix: the skipped receipt carries `detail` (the error text), `compactOnIdleV1` and the gc output print `reason: detail`. Test added (`🛌️idle/🧪️tests`).
3. The detached unit-cache uploader was spawned with `cwd` = cache root, which lies on the mounted rust image; a worker that lives hours (it did 3 h) pins the image so it can be neither detached nor compacted, defeating the very comment of the function. Fix: `uploaderSpawnOptionsV1(env)` starts in `os.tmpdir()`; the root travels as `--root`. Test asserts the working directory is neither the build's nor inside the cache root.
4. Dependency install sets (`d/m/j`): the collector `collectDependencyGenerationsV1` already exists and runs in the whole `cache gc` (superseded grace 1 h, retained 6 h, rollback 24 h, pressure rules; never a pointer-current, held or bound set). No defect found there; stale sets seen earlier were inside pointer retention. Not changed.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/📖️texts/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/💰️budget/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛌️idle/🟦️.ts` and `🛌️idle/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts` and its `🧪️tests/🟦️.ts`

## Tests
cache-gc budget 7 pass, idle 10 pass, uploader 15 pass, disk-recovery 32 pass.

## Open
- Image r (25 GiB) returns to the host only after the old uploader worker (pid 96411) exits (idle timeout) or is stopped by its owner; new workers no longer pin the image. Then `repo cache gc --idle` compacts it.
- Image-resident stores over their machine quota are still left to their owners (documented behaviour); not changed.

## Outcome (2026-12-15)
- Host free: 5 GiB -> 9-9.6 GiB (below the 12 GiB target: the 25 GiB in image r could not be returned, see Open). Image d compacted by 1.45 GiB.
- First os-mcp build retry: refused again by ELANEGROWTH, only 0.1 GiB short (9.0 GiB free, needs 6.3 GiB + 2.9 GiB floor).
- Second retry succeeded: `repo run @semio-tech/framework-os-mcp-rs:build --configuration=prototype` exit 0, 2425 s, run `20261215T084841256Z-39121-5y1rvn` (output in `.cache/f/runs/`).
- Followup for the one-time 12 GiB target: after the old uploader (pid 96411) exits, run `repo cache gc --idle` to compact image r.

## Urgent compaction of rust (2026-12-15, later)
- No process held `.cache/b/r/m` (lsof empty, pid 96411 gone, no cargo). `repo cache gc --idle` still refused: `lease-timeout` (another session's gc loop takes shared leases) and, with the new `detail`, the real defect behind the earlier unexplained `reclaim-failed`: `Owned capture requires its original signal`. The reclaim, shard-kick and shard ports in `🧰️maintenance/🟦️.ts` handed the bounded runner's child signal to `captureOwnedCommandV1` together with the lease `control`, which refuses any signal but the control's own. Fix: those three `run` closures pass `control` only.
- After the fix: `Reclaimed image rust: 47.48 GiB -> 19.41 GiB on the host`. Host free 4.1 GiB -> 33 GiB.

## ASIF cache images (online return of freed blocks)
Empirical canary (macOS Darwin 27.2, ASIF image, mounted the whole time): a 512 MiB file written and deleted left the backing at 518 MiB; the repo's own sibling-volume kick (`diskutil apfs addVolume` / mount / unmount / delete) returned it to 9 MiB within 4 s. The same kick on RAW images returned nothing. `diskutil image create blank --format ASIF` makes the volume root `root:wheel` (unusable with `owners`), and `hdiutil` cannot create ASIF; `diskutil image create from` of a UDRW seed keeps user ownership and case-sensitivity, `diskutil image resize` stretches it offline, in-place conversion is refused.

Design (schema first): `ImageProtocol` sparse schema `asif` block (`🪶️sparse/🧬️schema`): format, `minimumDarwinMajor` 25, magic `shdw`, convert/resize argument templates, staging names. New module `🪶️sparse/🔶️asif/🟦️.ts`: `nativeImageAsifSupportedV1(platform,darwinMajor)` (macOS 26+ only; Linux/Windows untouched), `nativeImageBirthPlanV1` (pure: legacy = seeded hdiutil create + resize; ASIF = seeded UDRW in a host staging dir, convert, diskutil resize), `runNativeImageBirthV1`, header detection. `🩺️storagekit` `nativeImageIsAsifV1` now also recognises the `shdw` header, so a file named `fixed.dmg` is never handed to `hdiutil`.

Wired and verified: shard images (`🧩️shard`: create converts via a sibling file and renames, resize uses `diskutil image resize` for ASIF files). 32 shard tests pass on real hardware, including "each shard gives its own deleted blocks back while all stay mounted". ASIF test file (5 pass): plan equals an independent Python model on fixture vectors, platform gate, header detection, failure cleanup, and the empirical canary (born by the plan, user-owned, case-sensitive, 128 MiB write/delete returned while mounted).

NOT wired (deliberately reverted): fixed images (`d,g,l,n,o,p,t`, and `r` when not sharded) via `🧹️cleanup/🎛️command` and the CAS volume. Their creator identity (`stamp`/`exact`, `image.json` size) compares the backing file size, which is constant for RAW but grows and shrinks for ASIF, so an ASIF fixed image would fail its identity checks after the first write. Rebirth in the new format of `r`, `d`, `p` therefore needs that identity (size excluded for ASIF, keyed by the header) designed first; no automatic legacy-rebirth rule was added and no manual rebirth was done. Until then: compaction stays the repo's idle detach/attach cycle, now working.

Files (besides the earlier list): `🍎️image/🪶️sparse/🧬️schema/🔣️.json`, `🪶️sparse/🔶️asif/🟦️.ts` and its `🧪️tests/{🟦️.ts,🔣️.json,🐍️.py}`, `🍎️image/🩺️storagekit/🟦️.ts` and schema, `🍎️image/🧩️shard/🟦️.ts` and tests, `🧰️maintenance/🟦️.ts`.

## Stale volume figure after compaction (2026-12-15)
Symptom: container free 82.5 GiB, host free 35 GiB, but the volume of `r` reported 5-6 GiB, so the cargo gate refused. Cause: the documented latch (`⚖️availability`): the volume samples the host free space when it attaches; the compaction re-attached `r` while the host was at 4 GiB, so it kept that figure. The repo's own cure is `refreshStaleImageIfQuiescentV1` (detach + attach under the exclusive lease, holder census), run by `cache gc`. It never cured it because (1) its runner passed the bounded child signal together with the lease control, which `captureOwnedCommandV1` refuses ("original signal"), the cycle stamped its 300 s retry window first, so every later pass said `retry-later`; (2) `gc` printed nothing for any skip; (3) `rustBusy` and `in-use` skips while other sessions' gc loops touched the image.
Fix: the refresh runner passes the control only; the receipt carries `detail` on failure; `cache gc` now prints `Image X keeps a stale available-space figure; refresh skipped: <reason> (<detail>)`. I removed the stale retry stamp once (cause fixed) and re-ran `repo cache gc --idle`: `r` volume avail 5.5 GiB -> 31-33 GiB, equal to host free (the true physical limit, as `nativeImageRealAvailableBytesV1` caps it). No test file was written to `r/m`.

## ASIF for fixed native images and the bounded-runner deadline (2026-12-15)

### Fixed-image identity keyed by format and logical capacity
Problem: a RAW backing file has a constant size, so creators and receivers stamped and compared its byte size; an ASIF container's file size follows its content, so every such comparison failed after the first write. Design (schema-first, no compat path):
- New neutral module `💾️storage/🪪️backing` (`🟦️.ts`, `🧬️schema/🔣️.json`, tests with fixture vectors and an independent Python model). The schema declares the formats `raw|asif`, the identity keys (`raw`: dev, ino, size; `asif`: dev, ino, header `shdw`), the capacity key (`filesystemBytes`), the ASIF magic and minimum Darwin major (single source, the ASIF birth module now reads them from here), and the rebirth event `backing-format-rebirth`.
- Receipt `image.json` (`ImageReceipt`, fixed receipt, envelope, initial facts schemas): optional `format` (default `raw`), `size` only for raw. The module enforces the coherence (asif has no size, raw has one). Identity stamps and facts carry `format:"asif"`; size is ignored for ASIF. Size comparisons while a backing stays in use now go through `nativeImageBackingMatchesReceiptV1`, `nativeImageBackingSizeAdmittedV1` or `nativeImageBackingIdentitySizeV1` (constant 0 for ASIF); the Rust mounted-receipt validator and the store custody (`products_retirement.rs`, schema field `backingFormat`) accept the ASIF form. Quiescent-bound checks (retirement expectation, publication, protected parent) keep size and allocated bytes.
- Birth: top-level fixed images (and the CAS volume) are born ASIF where `nativeImageBackingFormatPolicyV1` admits it (macOS, Darwin 25 or newer) through `runNativeImageBirthV1`; nested funded and persistent-state children stay RAW. Layout: the neutral module is outside the mounted-image backend, so the backend-law fixture gained no new entanglement.
- Rebirth lifecycle event `backing-format-rebirth`: `repositoryPartitionFormatDueV1` (declared format differs from policy, darwin only, sharded partitions skipped, missing or corrupt receipt not due) feeds `repositoryPartitionRegrowDueV1`; in maintenance a format-due partition is retired whole at quiescence (no in-place grow) and born empty by the next opener; `cache gc` prints a distinct bilingual retire and dry-run message. Applies to graph, rust (via shards), products, dependencies. tools, diagnostics, nx, leases keep RAW until their natural rebirth. Nothing is detached or reborn while a process or lease holds it.

### Tests
- `🪪️backing/🧪️tests`: 5 tests (fixture vectors vs Python model, Ajv case schema, header detection, identity size). `📦️budget/🧪️tests/🪪️format`: 9 vectors for the rebirth decision. `🍎️image/🧪️tests/🔶️asif-fixed`: real-hardware canary through the real creator: ASIF header, user-owned, case-sensitive, file size changes with content while the identity matches, deleted blocks return while mounted after the trim (passes). Grow tests (TS) 7 pass; CAS volume test asserts the born format equals the policy.
- Not compiled (cargo belongs to another agent): `🍎️image/📈️grow/🦀️.rs` `grown_receipt`, the mounted receipt validator `📜️receipt/🦀️.rs` (+5 fixture cases in `bindings.json`), `products_retirement.rs` (`backing_sparse`).

### Regression: bounded command runners
`captureOwnedCommandV1` takes an optional `deadline` signal beside `control`; its abort terminates the child tree and rejects with its reason, while the original-signal rule is unchanged. The maintenance runners use `ownedImageCommandV1`. Tests `📥️capture/🧪️tests/⏱️deadline` (2 pass: hung child killed at its own deadline, foreign signal still refused).

### Results
Baseline (213 suites, before the storage edits): 191 pass, 25 fail (pre-existing). Final results are appended below.
Final (same 213 suites plus the 2 new ones): 190 pass, 24 fail by parsed summary lines (the 2 baseline failures with no per-file line, `🌐️platform/🧪️tests/🟦️.ts` and `🥒️.feature`, are not parsed); no suite is worse than its baseline (pass counts and pass/fail status compared per file); the 24 failures are all baseline failures. During the work the run exposed and I fixed: a neutral-to-backend layering regression (the module moved out of `🍎️image` to `💾️storage/🪪️backing`), missed size identities (`📇️format`, store identity and custody, maintenance receipt check, retirement `after.size` and the retirement expectation, which now skip size and allocation for ASIF). The retirement of a real ASIF image through `👁️existing` now passes on hardware.
