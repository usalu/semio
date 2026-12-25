# Is free memory judged correctly on macOS? (2026-12-23)

## Results

1. No clear accounting error. Nothing staged, no source changed, no probe run.
2. Purgeable, speculative and file-backed pages are counted as available, not occupied. Our figure is far below macOS's own, not above it.
3. The 5 to 8 GB "free with no headroom" cases are not a memory reading problem. They are reservations on top of the floor, a waiting local request, or a latched verdict.
4. The 3276 MB floor is not shown to be too large. In the recorded samples it is about the 95th percentile of the drop in available memory within 180 s. The sample is small (5 workers, 64 minutes).

## The reading

`R` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`

| step | place |
|---|---|
| `available = free + max(inactive + speculative, file-backed + purgeable)` | `R/📡️sampling/🟦️.ts:37-40` |
| compressor credit is 0 on darwin | `R/📡️sampling/🟦️.ts:269` |
| pressure level | `R/📡️sampling/🟦️.ts:255-262` |
| pressure charge (darwin: only swap above 25 % of RAM, at most 7.5 %) | `R/📏️decision/🟦️.ts:780-784` |
| floor = 20 % of total, clamped to 1536..4096 MB | `R/📏️decision/🟦️.ts:205-208`, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json:241` |
| spare = min(available - floor - unrealized, managed budget) | `R/📏️decision/🟦️.ts:848-851` |

* `vm_stat` "Pages free" excludes speculative pages and file-backed pages include them. `max` (not a sum) counts them once.
* The one conservative spot: when the inactive side wins the `max`, file-backed pages on the active list count as occupied. `vm_stat` does not give that split, and `max` is a safe lower bound of the union. Not changed.

## Hub comparison (32 GB, one `vm_stat`, 16 KB pages)

free 127084, inactive 720530, speculative 15222, file-backed 229425, purgeable 3432, compressor 277215; swap used 6044 MB; pressure level 1.

| figure | value |
|---|---|
| ours: free + inactive + speculative | 13.5 GB (41 %) |
| free + file-backed + purgeable only | 5.6 GB |
| macOS `memory_pressure -Q` / `kern.memorystatus_level` | 78 % (about 26.8 GB) |

macOS's percentage also counts pages that can only be freed by compressing them, so it is not "available without swapping". Following it would loosen the guard.

## Why workers with free memory refuse (`repo fleet status --json --section=fleet`, about 21:50)

| machine | available MB | why |
|---|---|---|
| g1-m02 | 6162 | 0 MB free: floor 3276 plus 2886 "running work, light lane, memory pressure" |
| g1-m11, m15, m17, m22 | not listed here | a local request waits; a lent unit of 256 MB would delay it |
| g1-m14 | not listed here | pressure warn (correct: the coordinator's 8071 MB compressed at 21:47) |
| g1-m20 | 7173 | says 3897 MB free for a 256 MB unit and still refuses |

* g1-m02 split (derived, not measured): pressure charge 0 (swap 1013 MB is below 4096, no darwin compressor credit), light lane 1024 MB, so about 1860 MB is memory reserved by grants and not yet used.
* g1-m20 is most likely the 5 s admit latch: the sentence takes the latched reason with the current numbers (`🌐️remote-execution/🌡️load/🟦️.ts`, `buildRemoteExecutionLoadReportV1`). Inference, not traced live. The wording is misleading.
* g1-m08, m16 and m18, named by the coordinator, reported headroom at the time of this reading. The flag flaps (`headroom-flapping.md`).
* "physical" refusals are a second check with its own 1024 MB reserve: `available - 1024 - committed < peak` (`🌐️remote-execution/🗓️scheduler/⚖️placement/🗣️standing/🟦️.ts:32-35`). The committed charge counts only what a running action has not grown into yet (`⚖️placement/🟦️.ts:108-113`), so no double count. The 32 refusals themselves were not replayed.

## Floor and reserves on 16 GB

Reserves: floor 3276 MB; light lane 1024 MB; interactive reserve 4096 MB (binds only in the budget, and only when measured unmanaged memory is smaller, which it rarely is on a worker running an agent session); `repo fleet run` physical reserve 1024 MB.

Floor history (from `headroom-flapping.md`): 12.5 % until 2026-12-09, then 20 % after the host panic of 2026-12-06.

Replay `memory-judging-floor.py` over `🗑️generated/memory/samples.jsonl` (965 samples, g1-m10, 11, 14, 16, 18, 193 each):

| measure | MB |
|---|---|
| available p1 / p5 / p50 / p90 | 3614 / 6803 / 7066 / 8136 |
| drop within 60 s, p90 / p95 / p99 / max | 1126 / 1660 / 3534 / 5275 |
| drop within 180 s, p90 / p95 / p99 / max | 1976 / 3307 / 4253 / 5275 |
| grants booked minus observed (upper bound, top 5 grants only observed), p50 / p90 | 1842 / 3311 |

| samples | count | pressure warn | swap-out rate at least 16 MB/s |
|---|---|---|---|
| available below 3276 | 4 | 4 | 50 % |
| available at or above 3276 | 961 | 21 | 0.3 % |

* The drops include admitted work, so they overstate what the floor alone must absorb.
* Four samples below the floor cannot show where harm starts. They do not argue for lowering it.
* The larger block is booked but unused memory, about as large as the floor. Tightening bookings (learned peaks, faster release) is the lever that does not weaken the guard. Not analysed further here.

## Not done

* No 3 GB allocation probe. No permitted `repo fleet run` kind allocates a chosen amount, and the hub comparison already shows the reading is on the careful side.
* No type check or test run: no code changed.
* The charge under measured pressure was not retried (`offload-saturation-refusal-causes-2026-12-23.md`).

# Follow-up: bookings without use

## Results

1. Grants of the native `repo` holder are never measured. Nothing is swallowed: it never samples. `⌨️command/🏃️run/🦀️.rs:545,567,577` pass `admission::observe_holder`, which always answers `Unmeasured` (`🎫️gate/🚪️selection/🦀️.rs:121-125`); only the learning path measures (`learning.rs:182`), and offloaded runs drop learning (`learning.rs:139`). Live proof on the hub: a `cargo` grant of `repo cargo` with a fresh heartbeat, no measurement and no `.stats`, while the TypeScript observer read the same pid from outside (882 MB).
2. An unmeasured grant takes spare memory on top of its resident tree only when it is retained, carries a unit peak or is still ramping. Other unmeasured grants have 0 unrealized after the ramp. My first messages overstated this.
3. Stage `~/.local/share/semio/resident-charge-stage` (not landed): TypeScript readers give each unmeasured grant the resident size of its tree (pid and start time certain, other holders' trees excluded), so the charge is max(booking, tree). The budget side is unchanged: it already counts the booking once.
4. Items 2 (MCP grants) and 3 (background waiters) are not staged.

## Unmeasured grants seen (top five rows per machine, so a lower bound; `memory-judging-unmeasured.py`)

475 distinct grants, 12 machines. Older than 5 minutes, never measured: 17 of 86 (`cargo/batch` 6 of 6, `command/batch` 10 of 12, `command/interactive` 1 of 5).

## g1-m02 at 21:51

Five grants, booked 3956 MB: `components describe` (command, 2048 booked, no measurement, 47 min; warden saw cargo 695 MB and script 669 MB) and four MCP server grants (booked 466 to 488, measured 233 to 244, 17 to 69 min). The 2048 stayed above the 1024 cap for unmeasured grants, so it has a floor or an exclusion; its grant file was never read (13 workers, no census admitted).

## Waiting requests (scheduler reasons, 21:50)

m11 `command` 1280 MB (2 waiting), m15 `cargo-growth` 621 MB (6), m17 `command` 2048 MB (12), m22 `cargo` 1807 MB (17). A lent unit is refused because every waiting local request of the classes top, interactive, batch and tooling reserves its need against the drained room (`📏️decision/🟦️.ts:913,925`).

## Open

* Rust observer: `observe_holder` should measure without learning. Stages of TypeScript do not reach the native binary.
* Rust decision has no `residentMegabytes`; only TypeScript admission (remote lending, TypeScript gate) uses it.
* Error counting in the TypeScript heartbeat: not done.
* Item 2: another stage `mcp-idle-release-stage` exists; check it before changing the booking rule.
* Item 3: needs a replay of recorded waiter lists; the recorded samples hold no waiters.

## Stage checks (`resident-charge-stage`)

* `repo stage test` on `🎫️gate/🫙️resident/🧪️tests/🟦️.test.ts`: 9 pass, 0 fail (TypeScript against the Python oracle, recorded g1-m02 and hub cases).
* `repo stage typecheck`: fails with 35 error lines in importers (tests and callers); none in the three staged files or the new module. Not compared with a run of live without the stage.
* Not run: the other gate, status and decision tests. The land check selects them.
* Admission now runs `ps` (at most every 5 s per process, 3 s timeout) while it holds the ledger lock, only when an unmeasured grant exists. On Windows there is no tree and the booking stays.
* The one-worker trial by policy list is not built: the change has no switch.

## Native holder measurement (staged 2026-12-24)

Stage `~/.local/share/semio/native-holder-measure-stage` (stacks on `resident-charge-stage`, not landed): `observe_holder` publishes the holder's process tree (at most one walk per 5 s), the native admission and rebuild question fill `residentMegabytes`, the Rust decision charges max(booking, tree). Rust is parsed with rustfmt only, not compiled or tested. Takes effect with the next native binary.
