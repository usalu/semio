# 🧮️ Why the fleet lent almost no test files, and the fix (2026-12-22)

Package: `~/.local/share/semio/admission-width/` (`manifest.json`, `files/`, `README.md`). Nothing is landed. "Measured" is a reading or a test, "replayed" is the real decision code on recorded worker states, "assumed" is marked.

## Result per worker (replayed)

Parallel test files each worker would lend, from its recorded host sample, published grants and waiting requests at 17:25. Three kinds of file: one nobody measured, asked through `repo fleet run test-file` (3072 MB today) or through a gate (2304 MB today), and one with a declared or learned need of 768 MB.

| Worker | waiting | unmeasured, fleet run: before | unmeasured, gate: before | unmeasured, both routes: after | 768 MB: before | 768 MB: after |
|---|---|---|---|---|---|---|
| m02 | 6 | 0 | 0 | 0 | 0 | 0 |
| m06 | 1 | 0 | 0 | 0 | 0 | 1 |
| m07 | 0 | 1 | 2 | 3 | 4 | 8 |
| m08 | 8 | 0 | 0 | 0 | 0 | 0 |
| m10 | 3 | 0 | 0 | 0 | 0 | 1 |
| m11 | 0 | 0 | 1 | 2 | 2 | 6 |
| m13 | 1 | 0 | 1 | 2 | 1 | 5 |
| m14 | 1 | 0 | 0 | 1 | 0 | 3 |
| m15 | 0 | 0 | 1 | 2 | 2 | 6 |
| m18 | 1 | 0 | 1 | 1 | 1 | 3 |
| m20 | 5 | 0 | 0 | 0 | 0 | 0 |
| m21 | 3 | 0 | 0 | 0 | 0 | 0 |
| m22 | 12 | 0 | 0 | 0 | 0 | 0 |
| **sum** | | **1** | **6** | **11** | **10** | **33** |

- With no local request waiting the sums are 4 / 11 / 25 / 22 / 68.
- Five workers stay at 0 while their local queue is long. Their own waiting work takes the free memory first; that is intended.
- Limits of the replay: only the first waiting request is published, so the ones behind it are assumed at its size, at most 1024 MB; every request is assumed to wait for 20 s; m10 and m22 publish only 8 of their 10 and 13 grants, so their figures are too high rather than too low. The machine state is one moment. The effect on the live fleet is not measured.

## The five questions

**1. What occupies the memory (measured, footprint, MB)**

| Worker | available | fleet boot tree | of it replica daemon | Claude app | git fsmonitor | booked in the gate |
|---|---|---|---|---|---|---|
| m13 | 8164 | 2914 | 2003 | 1744 | 766 | 4015 |
| m14 | 7077 | 2846 | 1675 | 2193 | 663 | 2298 |
| m20 | 7452 | 2499 | 2316 | 2902 | 418 | 4152 |
| m21 | 6940 | 4892 | 3704 | 1244 | 250 | 1636 |
| m02 | 6973 | 3758 | 2685 | 3623 | 919 | 3285 |
| m08 | 6990 | 4370 | 2914 | 3839 | 988 | 4392 |

About 7 to 8 GB of 16 are available everywhere. The memory is there; the books and the admission rules did not lend it. The largest own consumer is the native replica daemon with 1.7 to 3.7 GB per Mac.

**2. Is "free" right on macOS?** Yes, on the hub: the sampler and `vm_stat` agree (about 12,988 MB), `memory_pressure` said 77 percent free. Not compared on a worker. "0 MB are free above the floor" was a wrong sentence: the figure also subtracts reservations nobody uses yet, the light lane and the pressure charge. The text now names them.

**3. Floor and size per test file.** The floor of 3276 MB (20 percent) stays: I found no evidence for a lower one. The size was too high:
- Seven real test files on the hub peaked at 23 to 178 MB footprint for the whole process tree, 54 to 236 MB resident. My reading equals the `footprint` tool on the largest process of every file it could read (6 of 7).
- The learned `test-file` class on the hub: 16 samples, median 290 MB, peak 580 MB. Other test classes reach 1553 MB, one outlier 3773 MB.
- The 2304 MB came from resident sizes. The new default is 1536 MB. A file that needs more declares its row (9 files do, up to 4600 MB) or is sized by its measured peak, which goes first.
- The seven files ran with `bun test` directly, without the launcher and the snapshot preparation (768 MB floor, unchanged).

**4. Own roles.** Not changed. The replica daemon belongs to the fleet-productivity session; the numbers above are for it.

**5. Why waiting requests blocked lending.** The gate held back the SUM of the needs of all waiting local requests, although they run one after the other. On m22 that was 12 requests. Now only the head of the line is held back, and lent work that already runs counts against the rest, so the head never waits for a lent job.

## What else was wrong
- A worker offered itself for gate work only if a full 2304 MB fitted. A worker with 1.5 GB free took nothing, not even a 600 MB file. It now publishes the largest size its own lease would accept (`need.ledger`), which the scheduler already knew how to read. This also removes the accept-then-refuse round trips (m21: 24 memory refusals in its last 120 log lines).
- The closed load report did not allow `need.learned`, but the agent sends it once it has learned a class. The first learned peak would have made every following report of that worker invalid. No worker shows it yet; a test reproduces it. Fixed in the schema.

## Tests
- Changed or new tests in TypeScript with Python oracles: 100 pass, 0 fail (9 files). Rust crate `capacity-decision`: all tests pass, with a new one that decides every lent vector like the oracle.
- Wider run, unchanged base against package: 172 host-capacity files, 32 remote-execution files, the remote-operation tests and 23 files that import the changed modules. No failure that the base does not have too, except `zz-parent-grant.test.ts`, which calls `repo` and cannot work outside the checkout. One test (`💤️idle-grant`) failed once under load and passed 3 of 3 alone.
- 13 host-capacity files could not run in the copy (8 need the managed Python environment). They must run in the live tree after landing.
- Type errors in the 16 changed TypeScript files: 0. Their importers were not typechecked: a full `tsc` over the closure ran out of memory at 4 GB.

## Not done
- **Grants without a reading.** Commands on m08, m11, m18 and m20 were charged in full for up to 55 minutes because the Rust holder reported no footprint. Replayed with a reading of 250 MB: 11 → 13 and 33 → 36 files. The cause on the workers is not proven, and a fix needs a native release.
- The Rust status readers that embed the load report schema were not rebuilt.
- Baseline failures that exist without this package, for example `🏋️unit-admission` (3335 MB unit) and `🌐️fleet` (critical pressure), were left alone.
- m03 and m04 were not in the load table and the tail of their agent logs is a crash trace. On m03 it is `definitions.FleetQueueProtocol.const` of an undefined definition, which looks like code and schema of different versions (assumed). Not investigated further.
