# Headroom flapping: why idle 16 GB minis drop out of the idle fleet

Roots: `RE` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution`, `FS` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status`.
`single-machine-fleet-power.md` and `fleet-utilization-audit.md` do not exist in this ticket folder; `fleet-monitoring.md` was read.

## 1. Where `headroom` comes from

`RE/🛰️agent` builds the load report every 5 s (`loadIntervalSeconds`) with `buildRemoteExecutionLoadReportV1` (`RE/🌡️load/🟦️.ts`). `headroom` is the verdict of `evaluateRemoteExecutionAdmissionV1` for the smallest unit (256 MB) as a `lent` request of the host capacity decision (`host-capacity/📏️decision`). `freeMegabytes` is the spare above the floor. The scheduler (`RE/🗓️scheduler/⚖️placement`, `placementHasHeadroomV1`) places only on `headroom:true` and sizes each action by its own peak against `freeMegabytes` (already per action). The worker re-decides every action live in `admit`. The verdict was a raw reading: every 5 s it was re-taken, so any 5 to 15 s event flipped the flag.

## 2. The memory hypothesis is already handled; it is not the cause

- The sampler (`host-capacity/📡️sampling`, `parseDarwinCountersV1` and `reduceHostSampleV1`) already counts free + the larger of inactive/speculative and file-backed/purgeable + half the compressor. The "0 to 3.7 GB free" figure is `freeMegabytes` (spare above the floor), not available memory. A new test pins it: a warm 16 GB Mac with 468 MB of free pages reads as 5468 MB available, pressure normal, headroom true.
- Correlation over `fleet-monitor.jsonl` (63 samples, 01:13 to 02:15 UTC, 553 host-sourced worker rows): available memory was 6 to 8 GB in 371 rows and at least 8 GB in 180; below 4 GB in 2. Pressure was normal in 551 and warn in 2. No-headroom share: 21 % of rows with 6 to 8 GB available, 11 % with at least 8 GB: it does not follow available memory. Idle 16 GB rows (CPU below 30 %, load below 3, pressure normal): 24 of 305 (8 %) had no headroom.
- Memory is only tight through fixed charges. Floor on 16 GB = 3276 MB (20 %, raised from 12.5 % = 2048 MB on 2026-12-09 after the host panic; `🔣️policy.json` `floorBasisPoints`), plus the pressure charge for compressed/swapped memory (up to 7.5 % = 1229 MB; the typecheck log showed 2397 MB charged), plus unrealized charges of running units. So spare = available (7 to 9 GB) - 3.3 GB - charges = 0 to 4.7 GB.

## 3. Root causes (live scheduler table, 2 x 40 polls at 5 s: `🗑️generated/headroom-before.jsonl`, `headroom-after.jsonl`; both windows ran against the unpatched agents)

Refusal reasons of the 560 readings of the 14 admission-driven machines (m04 `disk-full` and m08 `partition-detached` are other mechanisms and excluded): 443 headroom, 101 `queue-order`, 16 `memory` (spare under 256 MB). Over both windows 178 readings were `queue-order`.

1. **The sealed tooling publication of the machine itself (dominant, 98 % of the `queue-order` readings).** 175 of 178 readings name the first local waiter as `command` needing 5120 MB (142), 6555 MB (18), 5384 MB (6) and similar: the `publicationMegabytes: 5120` reservation of `🏛️sealed/🔁️promoter/🎟️capacity` (learned peak up to 6555 MB). On a 16 GB mini it needs available >= 3276 + 5120 = 8396 MB, which the machine only reaches by chance (7 to 9 GB), so the request waits in the queue until the override (`load.overrideAfterMilliseconds` 120 s, and only while nothing works). A `lent` unit is refused for the whole wait ("a lent unit of 256 MB would delay it"), so an idle mini (m07: load 0.6 to 2, nothing running) reports no headroom for 60 to 90 s at a time, again each time the replica brings new changes and a promotion is due. That is the "fixed reservation larger than a 16 GB machine can give", but it is the machine's own tooling job, not the lent check.
2. **Momentary events flip the raw reading.** `memory` readings (spare 0 to 217 MB) lasted 1 to 7 polls, short `queue-order` blips 1 to 5 polls (m02, m16, m18, m03, g1-server). These are what produced the 0 to 3 candidate swings inside a minute.
3. Structural, unchanged: the floor and pressure charge above (a policy decision after the 2026-12-06 host panic; tests encoding the old 2048 MB floor are stale, see section 6).

## 4. Fix

Schema first (`RE/🌡️load/🧬️schema/🔣️.json`, `Policy`): `holdRefusalMilliseconds` 20000, `holdAdmitMilliseconds` 5000, `forgetAfterMilliseconds` 60000, `momentaryReasons` `memory`, `queue-order`, `load`, `pressure-warn`.

- New pure module `RE/🌡️load/🫧️hysteresis/🟦️.ts`: `settleRemoteExecutionAdmissionV1` (latch: a momentary refusal is reported only after it lasted 20 s; a reported refusal ends only after 5 s of continuous admission; every other refusal, such as critical pressure, slots, disk or toolchain, shows at once; a latch not read for 60 s starts afresh) and `createRemoteExecutionHeadroomSettlerV1(now)` (closure over the clock).
- `RE/🌡️load/🟦️.ts`: `buildRemoteExecutionLoadReportV1` takes an optional `settle`; it re-exports the module. The worker state and `why` follow the settled verdict.
- `RE/🛰️agent/🟦️.ts`: the agent creates one settler per run and passes it to every report. Only the report (the flag the scheduler and the idle-fleet count read) is smoothed; `admit` per action stays the live decision of the worker, so nothing is lent that the machine would refuse.

## 5. Tests

- `RE/🧪️tests/🫧️headroom-hysteresis/🟦️.ts` (5 pass): language-neutral vectors `🔣️.json` (11 sequences: blip, sustained refusal latch and recovery, memory dip, alternating blips, critical pressure, slots and disk, load spike, sustained load, raised pressure, interrupted recovery, forgotten latch), the independent Python oracle `🐍️.py` (same results, reads the schema), the closure settler, the report integration (an idle 16 GB mini with a local waiter for 15 s keeps `headroom`, loses it at 20 s, regains it 5 s after the wait ends; worker state and `why` follow), and the warm 16 GB Mac memory reading.
- Typecheck of the four touched/new TypeScript files: clean (`repo typecheck --local --no-importers`).
- Unchanged and green: `🔥️cpu-headroom` 3, `🧯️rejected-report` 1.

### Before/after from the live samples

The live agents run the sealed implementation, which has 10 to 16 unpromoted changes (they reach no command until a landing promotes them); I did not force `SEMIO_REPO_SEAL=promote` because it would publish everyone's pending edits. So the "after" is the recorded live readings replayed through the new latch (`🗑️generated/headroom-replay-fleet.ts`; cadence and reasons exactly as recorded, m04 and m08 excluded):

| window | no-headroom polls | flips | machines with headroom per poll |
|---|---|---|---|
| 1 (40 polls) | 117 -> 86 | 17 -> 9 | min 9 max 13 mean 11.1 -> min 10 max 14 mean 11.8 |
| 2 (39 polls) | 102 -> 79 | 8 -> 7 | min 8 max 11 mean 10.3 -> min 9 max 13 mean 10.9 |

Blips (m02, m16, g1-server, m18 and most memory dips) disappear completely; m07 (a 60 s publication wait) is shortened by 20 s only. What remains is the sustained cause 1. The steady state for idle minis is therefore not reached by hysteresis alone.

## 6. Open (needs a policy decision, not changed here)

Decided and implemented afterwards: see `publication-vs-lent.md` (the `background` class does not block `lent`; the publication is sized as learned peak plus bounded margin under a per-machine cap and degrades instead of waiting for ever). The bullets below are the state before that decision.

- The publication request (5120 to 6555 MB) on 16 GB minis: stagger or serialize promotion (publish once and let the replica ship the sealed snapshot), size it down per machine class, or exempt a batch `tooling publication` waiter from blocking the `lent` class while nothing else runs on the machine. Any of these edits `🏛️sealed/🔁️promoter/🎟️capacity` or the `lent` rule of `host-capacity/📏️decision` (line `lent&&localWaits`), shared with every local build, hence not done unasked.
- Pre-existing failures, not caused by this change (they fail without `settle` and encode the 2048 MB floor of before 2026-12-09): `🧪️tests/🏋️unit-admission` 6, `🧿️refusal-facts` 2, `🔎️why` 2, `🌐️fleet` 6 of the remote-execution tests; the `fleet-status` suite has 4 failures (finding `worker-cache-refused-retired`, golden corpus, heal audit) and the help snapshot test "graph help describes the defaults by query scope" fails on catalogue text that was already edited.
- Verify live after the next promotion: `bun 🗑️generated/headroom-poll.ts 40 5000 > after.jsonl` then `python3 🗑️generated/headroom-summary.py after.jsonl` (flips and reasons per machine).

## 7. Part 2: `--section=hosts` discoverable

- Catalogue `⚙️operations/🔣️catalog.json`: `--section` text (en, de) lists `hosts` and what it shows; new flag `--state`; `fleet status` synopsis, flags and description (en, de) mention the hosts section and the summary totals line. Regenerated: `⚙️operations/🗜️runtime/🔣️.json`, `📖️help/🗜️runtime/🔣️.json`, the help snapshot `🧪️tests/🧫️fixtures/📖️help/🔣️.json` (it was stale for `--graph-policy` and `--what` and now carries those catalogue texts too).
- MCP: `🔌️mcp/🖼️assets/🏗️build-surface.json` (`--section` enum gains `hosts`, new `--state` enum) so `fleet_status` accepts `section:"hosts"`, `state`, `origin`; vectors added to `🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json` (valid hosts call, invalid state).
- Schema `FS/🧬️schema/🔣️.json` (and its runtime copy): `Policy.summary.delegatedSections: ["hosts"]`, `hostsSummary` (store layout and liveness), message `hosts.summary` (en, de). The TS parser lists delegated sections in its unknown-section error.
- Summary totals line (default `repo fleet status`, text form): `Machines: 13 of 21 report (8 silent); cores 28.5 of 132 busy; memory 104.8 of 224.0 GB available; power 144.7 W. Per machine: repo fleet status --section=hosts`. TypeScript: `FS/🖥️hosts/📇️summary/🟦️.ts` (pure totals plus bounded store reader through the store gate, 45 ms live), wired in `FS/⌨️command/🟦️.ts`. Native Rust twin: `FS/⌨️command/📊️status/🖥️hosts/🦀️.rs` (same totals, appended after `running::lines`), `FS/⌨️command/📊️status/🦀️.rs` (`route` returns `None` for delegated sections so the TypeScript command answers them; summary appends the line), route test in `FS/📥️readers/🧭️native/🦀️.rs`.
- Tests: `FS/🖥️hosts/🧪️tests/📇️summary.test.ts` (4 pass) over the language-neutral `🧫️summary.json` (4 cases incl. a rounding tie), the Python oracle `📇️summary.py` (zero mismatches), a policy-equality check against the hosts policy, and a real store directory test. The Rust totals pass the same `🧫️summary.json` when compiled standalone (`cargo test` in a scratch crate); the in-tree Rust tests could not run here (`repo test-rust` ended with `Compiler partition custody refused: Unavailable(Identity)`), so `repo test-rust semio_framework_repo_fleet_status_readers::status::hosts::tests::the_totals_equal_the_shared_cases_of_the_typescript_twin` (and `...::origin_names_follow_the_pattern_of_the_policy`, `...::native::tests::every_status_form_is_routed_natively`) still has to run on a machine with a compiler partition; the crate itself was not compiled.
- Hosts view suite `FS/🖥️hosts/🧪️tests/🟦️.test.ts`: 58 pass (unchanged).

## 8. Files

Changed: `RE/🌡️load/🧬️schema/🔣️.json`, `RE/🌡️load/🟦️.ts`, `RE/🛰️agent/🟦️.ts`, `FS/⌨️command/🟦️.ts`, `FS/⌨️command/📊️status/🦀️.rs`, `FS/📥️readers/🧭️native/🦀️.rs`, `FS/🧬️schema/🔣️.json`, `FS/🧬️schema/🗜️runtime/🔣️.json`, `⚙️operations/🔣️catalog.json` and the three regenerated derivatives, `🔌️mcp/🖼️assets/🏗️build-surface.json`, `🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json`, `fleet-monitoring.md` (gap list).
New: `RE/🌡️load/🫧️hysteresis/🟦️.ts`, `RE/🧪️tests/🫧️headroom-hysteresis/{🟦️.ts,🐍️.py,🔣️.json}`, `FS/🖥️hosts/📇️summary/🟦️.ts`, `FS/🖥️hosts/🧪️tests/{📇️summary.test.ts,📇️summary.py,🧫️summary.json}`, `FS/⌨️command/📊️status/🖥️hosts/🦀️.rs`.
Ticket scripts (keep): `🗑️generated/headroom-poll.ts`, `headroom-summary.py`, `headroom-replay.ts`, `headroom-replay-fleet.ts`, `hosts-summary-once.ts`. Outputs to delete at close: `headroom-before.jsonl`, `headroom-after.jsonl`, `headroom-*.err`, `headroom-typecheck.txt`, `headroom-rust-tests.txt`.
