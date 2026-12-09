# Capacity queue: why a no-op `check -p semio-framework-repo-cli` waited 1340 s

Method: `capacity-queue-sampler.py` read `repo capacity status --json` and `repo leases status --json` every 20 s, 14 times (4.7 min), on the live 16 GiB host with about 6 agents. Run 2 of the live check (all producers skipped) spent 1189 s in the queue before its lane opened and 2m27s compiling; it was not a pure no-op because peers had changed sources, but its admission cost is the same for a fresh check.

## Who holds grants, for how long

- Grants alive per sample: 4 to 5. Holders seen: `cargo` (47 min held, 2 jobs), `cargo` (27 min, 1 job), `run` (8 jobs, 2825 MB, 3.5 min), `exec` (4096 MB), `maintenance` (1014 MB), `cargo-orchestration` (1024 MB), `cargo-growth` (3507 MB, supplement of one unit).
- Waiters per sample: mean 5.9, up to 9. Longest wait observed: 1366 s (a `run` asking 2048 MB). 58 percent of waiter-samples were `queue-order`, 42 percent `memory`.
- The budget: total 16 GiB, floor 3276 MB, unmanaged (processes outside the ledger) 4.1 to 6.1 GB, swap used 5.3 to 6.3 GB. Headroom was negative in 9 of 14 samples (min -4287, max +1170, mean -922 MB).

## Are grants sized well

Memory reserved versus what the grant held (grant-samples with an observed value):

| operation | reserved / observed | avg reserved | avg observed |
|---|---|---|---|
| cargo-orchestration | 4.51 | 1024 | 227 |
| run | 1.89 | 2575 | 1365 |
| maintenance | 1.83 | 1014 | 554 |
| exec | 1.65 | 4096 | 2481 |
| cargo | 1.19 | 1741 | 1469 |

Over-reservation averages 3534 MB per sample against 788 MB of under-reservation. The single largest event of the window was the opposite: a `cargo` grant of 2637 MB (2 jobs, held 47 min) grew to 4562, 6827, then 7403 MB observed. That pushed headroom to -3.7 and -4.3 GB for about 60 s and froze every admission until it ended.

For `cargo check` specifically: the five learned `cargo:check:semio-framework-repo-cli` runs peak 470 to 795 MB for the whole tree, the 16 `cargo:check` runs have a median of 300 MB, 15 of 16 at most 795 MB. The grant of such a check is 1549 MB: the orchestration floor of the learned unit count (461 MB) plus a typical rustc unit of 1088 MB, charged to every job (`boundCargoRequestV1`, "a learned share of the default must not price a job below what rustc takes"). The observed trees of those grants were 330 to 700 MB, so about 1 GB of every check grant was a code-generating unit price for a metadata-only unit that often does not run at all.

## Fairness

The queue is FIFO with head-of-line promotion. In the 14 samples no `queue-order` waiter would have fit the headroom (0 of 48), so the queue did not starve small requests that could have run: they waited behind the head, who waited for memory. The wait is memory, not ordering. The long 1366 s wait was a head-of-line request of 2048 MB that only fits when four other grants end.

## Does a no-op cargo check need a big grant

No. A forecast-quiet reservation exists (`forecastHostQuietV1`, `quietHostRequestV1`) but only for bazel and for operations marked `forecast`; a `cargo` request is never forecast-quiet, and cargo has no upgrade hook (only the bazel executor calls `upgradeBuildCapacityV1`). Cargo does have per-unit supplemental growth (`cargo-growth`), so a base grant does not need to cover the heaviest unit.

## Ranked causes

1. Admission is memory-bound with 4 to 6 GB unmanaged by the ledger and 5 to 6 GB swapped; nothing in this repo changes that.
2. Reservations above use: orchestration 1024 vs 227 MB observed (the floor was measured before the snapshot became a byte buffer, see its `floorSource`), run 1.9x, cargo check 3x. Reserved but unused memory averaged 3.5 GB per sample, which at a 16 GiB host is the size of two more concurrent checks.
3. One under-reserved long holder (2637 reserved vs up to 7403 MB) blocks everybody for a minute at a time.
4. Cargo has no forecast-quiet start.

## Fix implemented (top attributable cause, cargo check pricing)

`cargoUnitMegabytesV1(subcommand)` prices a rustc unit of a subcommand from the new policy field `subcommandUnitMegabytes` (`check`: 640 MB, with its evidence in `subcommandUnitSource`), every other subcommand stays at the typical 1088 MB. `boundCargoRequestV1` and `cargoReducedStartMegabytesV1` take the subcommand; the two callers (the repo host-capacity door via the grant lineage, and the tool admission via `cargoSubcommandV1`) pass it. A fresh repo-cli check now books 461 + 640 = 1101 MB instead of 1549 MB (-448 MB, 29 percent); a learned larger unit is kept. Test: `🧪️tests/🦀️cargo-grant/🟦️.ts` (19 pass, the 1 skip is the Windows-only batch test). It takes effect after the next install of `repo`.

Not changed, proposed next: (a) learn the orchestration floor from its own observed peaks instead of the fixed 1024 MB (needs warden-kill evidence first, because the warden killed an orchestrator at 1960 MB once); (b) lend the idle part of retained interactive reservations, today only batch grants are lent; (c) a forecast-quiet start with an upgrade hook for cargo; (d) a faster growth correction for a grant that outgrows its reservation by more than 2x.

Unrelated failures seen: 7 tests in `🦀️cargo-scaling` (fleet execution) fail identically with and without this change.

## Follow-up: the three items of the coordinator

### 1. Under-reservation and learning

- Charging: the ledger already charges actual resident memory. `committedHostMegabytesV1` returns `max(booked, resident)` for a ramping or retained grant and `resident` for a settled one, so the -3.7 GB headroom of the sample was honest, not a bookkeeping gap. A grant whose resident memory is unknown (`observedMegabytes: null`, seen for 1654 s on one cargo grant) is charged its reservation only; that is the remaining honesty hole and needs the observer, not the ledger.
- Which unit: the run (a 47-minute `cargo` grant, 2 jobs, 2637 reserved, 4.5 to 7.4 GB used) left no learned sample, so its crate cannot be named from the store. The only classes with such peaks and durations are `cargo:test:semio-s-artifact-shooting-shooting` (8.2 GB, 2845 s) and its sibling, both learned 22 days ago.
- Root cause of the missing sample: a finished run teaches only when it ran on a host that was not under memory pressure. The run that outgrows its reservation is the run that pressures the host, so exactly the runs that need a larger forecast are never learned, and the next forecast stays as small as the one that failed.
- Fix: a run that `overran` its booking (measured peak above its reservation) now teaches its class even under pressure, when it completed (or was stopped at its limit); failed or cancelled runs still teach nothing, and the learned peak is still clamped to the class ceiling. Implemented in the three places of the rule: `learnableHostRunV1` (TS, `overran` evidence, set by the tool admission and the host-capacity door), `outcome::record` and the native learner `learning.rs` (Rust, event field `overran`, schema property added). Tests: three new outcome vectors (shared by the TS and Rust owners), the estimates test, plus the existing ones unchanged.

### 2. Cargo quiet-forecast start with an upgrade hook

Not implemented; the analysis shows why it cannot be done by a small change.
- The native door prices a cargo run as `scale(declared fixed) + scale(declared per job)` with the learned ratio clamped to `minimumRatioBasisPoints` (3000 bp). For the declared 1536 + 2048 MB that is 461 + 614 = 1075 MB at the best forecast, so a learned-quiet check cannot be priced under about 1.1 GB however quiet it is; the earlier `unit` floor (now 640 MB for check) only matters above that.
- A tiny start needs (a) a lower ratio floor for classes with a quiet history, (b) the quiet/busy class split of the bazel forecast (`forecastHostQuietV1`) recorded by the native learner, which today cannot tell whether any rustc unit ran, and (c) an upgrade point. The upgrade point exists: the broker's per-unit growth (`decide` in the growth crate, owned by the examples agent) already books the extra a unit needs above the parent grant, so no new hook is required once (a) and (b) exist. I did not touch the growth crate.
- Evidence still needed before changing the floor: whether stale quiet forecasts (a source change after quiet runs) keep their job count under a small reservation. I did not want to find that out on the shared host.

### 3. `🦀️cargo-scaling` failures

Cause: the orchestration floor of a cargo run is 1024 MB (fixture `fleetControlMegabytes`), but the fixture host had 3800 MB available against a 3276 MB floor, 524 MB of room, so the orchestration grant waited for ever and the tests timed out after 5 s. Fix: `fleetAvailableMegabytes` and the queued fleet rows 3800 to 4400 MB (1124 MB of room, enough for orchestration, still too little for a full cargo ask). All 19 tests pass.

### Also changed for the native door

The cargo pricing change of the first section was only in the TypeScript door. `repo cargo` uses the native door, so `cargo::unit_megabytes(lineage)` (new) and a `unit_megabytes` parameter of `size_cargo` now carry the same rule in Rust, with a test next to the shared `cargo-tools.json` cases.

## Follow-up: a unit cancelled above its grant (rustc for `semio_hub_dag_component`)

Evidence: the warden cancelled `rustc --crate-name semio_hub_dag_component` (cdylib, wasm) at 7112 MB against a 6144 MB grant (`warden/cancelled/19639.4a319a35.json`, reason `danger`), which ended a 58 minute build.

- (a) Learned peak: `cargo::cancelled_units` / `learn_cancelled_units` (cargo-grant crate) read `<host-capacity>/warden/cancelled/*.json` after a Cargo run (kind `local-unit`, our pid among `ancestors`, `atMs` after the start, package from `--crate-name` with `_` mapped to `-`) and write the largest use above the grant as the package peak hint. `cargo_request` now charges every unit at least the hint of the package named by the lineage (`cargo::lineage_package`), so the next forecast prices it right. The TS door twins the per-subcommand unit (`cargoUnitMegabytesV1`) and the `overran` evidence.
- (b) Retry: `ToolAdmission::run` copies the not yet configured command, and when a Cargo build fails after such a cancellation it sizes again with the raised hint and admits through `owned` once, so it queues until the larger grant fits; interrupts, other failures and unsizable builds keep the first result.
- Tests: portable vectors `cancelledUnits` and `lineagePackages` in `🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json` (Rust), the `cargoUnitMegabytesV1` case in the TS cargo-grant contract.
- Not done: learning the orchestration floor and lending idle reservations (no further evidence yet).

## Follow-up: waiters that fit are never claimed while an upgrade that cannot fit waits

Live evidence (`repo capacity status --json`): the evaluation admitted cargo waiter `8010b93e` (2937 MB, "admitted ahead" in every other waiter's line) for 26 minutes, yet it never claimed, so 2937 MB were phantom-reserved and every later waiter was `queue-order`.

Root cause: `policy::pick` (`🎫️gate/🚪️selection/policy.rs`) treats any queued transition (upgrade, grow, rebuild, holder, inherit, lent) as `transition_ahead` and returns `Wait::Loan` for every new request whenever it also is `loaned` (a quiet grant or any transition makes `competing_ownership` true). The quiet `ui-contract-rs:generate` run (512 MB reserved, upgrade to 2925 MB, waiting 1500 s) is such a transition that cannot fit, so it blocked every request, including those the decision had admitted.

Fix: `transition_ahead(roster, evaluated)` only counts a transition the same evaluation admits (it is served this round, ahead of the new request); one that waits holds nobody back, because the queue decision already reserves its room against later requests through the barrier (`extra`, `maximumBypasses`, aging). Test: decisions vector "a new request that fits is admitted while an upgrade that cannot fit waits" in `🎫️gate/🚪️selection/🧪️tests/decisions.json`.

Session budgets: no `sessionCapBasisPoints` is set in the production policy, so the session cap was not the cause. `competitors` (Rust and TS twin) now only counts a competing session's waiter that fits the free memory now, so a session over its budget never leaves memory idle for a competitor that cannot use it. Test: `🧪️tests/🟦️.ts` in `📏️decision` plus a native case.

## Follow-up: the warden `danger` pass killed work that was inside its grant

Evidence (cancel record `62641.04f4a5e8.json`, 21:01): the memory safety law ended my `repo cargo` orchestrator (322 MB of a 1549 MB grant) and, in the same pass, the supervisor's `repo-mcp:install` cargo build (32 MB), while about 6 GB of unavailable memory sat outside the managed budget. Ending them freed next to nothing and destroyed work.

Law change (`🛡️warden/🪓️memory-safety/🟦️.ts`, independent oracle `🧪️tests/🪓️memory-safety/🐍️.py`):
- Ranking: after build-critical, last-resort and suspended, the subject furthest over its grant goes first (`over = megabytes - grantMegabytes`, 0 without a grant), then the former order (least sunk progress, largest footprint).
- Inside its grant: a subject whose footprint stays within its grant is a candidate only when everything eligible together can clear the deficit (`reach`); otherwise only subjects over their grant (or without one) are candidates, and the deficit is capped to those.
- Protected: `Policy.memoryProtectedLabels` (`repo-mcp:install`); the grant label now reaches the subject (`label`, carried to descendants of the labelled grant), and a protected subject is never eligible.
- Report: the verdict carries `helplessMegabytes` (the deficit nothing owned can relieve, when every eligible subject is inside its grant or none is eligible); the loop writes the bilingual `helpless` notice (at most once a minute) naming the largest holders outside the warden.
- Vectors: four new cases in `🧪️tests/🪓️memory-safety/🔣️.json` (inside-grant never ended and reported, largest over-grant first, `repo-mcp:install` protected, inside-grant ended when it alone clears the deficit); expectations written by the oracle, also regenerated for `🧯️out-of-memory-replay` (only the new field was added there). The warden test directory passes except the runaway loop test, which needs the ticket artifacts environment.

## Follow-up: a retained grant whose holder is blocked in a declared wait lends its reservation

Evidence: `graph-plan` (pid 11006) held two 1536 MB reservations (the oldest for over 19 minutes) while observing about 300 MB; its process waited for the graph image to attach, which hung on a wedged `diskarbitrationd`. Seven cargo requests of 1549 MB waited up to 28 minutes behind "reserved but not yet resident 2310 MB".

Cause: the holder (`holdHostGrantV1`, `🎫️gate/🟦️.ts`) lent only grants that are not retained (`if(retainsHostReservationV1(state))return;`); a graph-plan grant and every exact reservation therefore stayed fully charged however long the owner waited.

Change: a retained grant now lends (`lentSinceMs`, the existing state: excluded from the managed totals, so the queue fits beside it) while the whole process tree below its holder is blocked in a declared wait, which means every descendant published a wait marker (`<grant>.wait.<pid>`: image attach, lease queue, claim, headroom or capacity queue). Its own queue wait or an idle childless holder still lends nothing (the test "An exact reservation is still charged when its childless owner waits past the ramp" keeps holding). When the markers go (the wait ended, or a descendant works again) the holder takes the reservation back at once: `lentSinceMs` is dropped and `resumedAtMs` set, the same priority path as for every lent grant (the holder never queues again, its ramp restarts). Test: "A retained grant (a graph plan) whose child is blocked in a declared wait ... lends its reservation until the wait ends" in `🧪️tests/🚪️gate/🟦️.ts` (36 pass).

Not done: the Rust owners of grants (the graph-plan worker in `🎫️gate/🚪️selection/graph_plan.rs`) do not run this holder loop, so a Rust-held graph-plan grant is only lent when its holder is the TS `holdHostGrantV1`; whether the wedged pid was Rust-held is unknown (it ended before I looked), a twin in the Rust holder would be the next step. The attach itself must publish its wait marker (`bindHostCapacityWaitMarkerV1`) for this to trigger.

## Follow-up: the attach declares its wait, and the native holder lends too

Two gaps of the retained-grant lending are closed.

1. **The image attach is a declared wait for the whole `diskutil` call.** `withNativeImageAttachAdmissionV1` (`🍎️image/🚪️attach-admission/🟦️.ts`) opened an admission wait only while it queued for the machine-wide slot. The hold, which is the `diskutil image attach` itself, was invisible, so the wait marker `<grant>.wait.<pid>` of a holder whose child attaches an image never appeared. The hold is now one `enterScriptProcessWaitV1()` from slot grant to slot release (value, failure, cancellation or hold bound), and the process binds its wait marker once on the first attach (`bindHostCapacityWaitMarkerV1`), so a process that attaches without any other gate use still publishes. The hold bound (`holdMilliseconds`) bounds the wait. Test: "an attach is a declared wait for as long as its body runs on diskutil".
2. **One rule, three implementations.** The lending decision of the holder moved out of the interval of `holdHostGrantV1` into the pure `hostHolderLendActionV1` (TS, `🎫️gate/🟦️.ts`) and its twin `holder_lend::action` (Rust, `🎫️gate/🫳️holder-lend/🦀️.rs`). The tree walk `hostTreeWaitsV1` / `holder_lend::tree_waits` is ported the same way. An independent Python oracle (`🧪️tests/🫳️holder-lend/🐍️oracle/🐍️.py`, written as a table over the facts, not as the nested conditions) writes the stored vectors (`--write`, `--check`): 288 fact tables (every combination of lent, retained, childless and rebuild-booked against three own and three tree wait ages and two holder ages) and 311 trees (hand-made plus random, including the depth bound of 64). The TS test (`🧪️tests/🫳️holder-lend/🟦️.ts`) and the Rust test read the same JSON.
3. **The Rust holder (`📜️receipt/🦀️.rs`) uses it.** A retained receipt (retained and graph-plan kinds; the planned booking and the fixed rebuild scope never lend) reads the wait markers of its grant on every poll, walks the live process table only when a marker exists, and writes `lentSinceMs` or, on the end of the waits, `resumedAtMs` (the same re-acquire as TS). `stable_reservation` accepts a lent row only for such a receipt. `MonitorPolicy::with_lend_after` carries `wait.lendAfterMilliseconds`; without it a holder never lends, so every older caller behaves as before. Markers now carry the numeric `startMs` (the same identity as `ownProcessIdentityV1` and the grant rows), which the Rust holder compares with `process_start(pid)`; the string `start` stays for the TS reader.
4. **Limits.** The Rust holder resolves the tree through `ps -axo pid=,ppid=` (macOS, other unix), `/proc` (Linux) or the PowerShell listing (Windows), once per poll and only under a marker. A holder whose own process waits (`own`) is a TS-only fact: a Rust holder has no script wait episode.

## Follow-up: does the running warden run the victim law, relief efficiency, foreign reads

**1. Which code runs.** Warden 55904 (started 22:08:54) ran `bun 🛡️warden/⌨️main/🟦️.ts --handover 95230` straight from the working tree; bun reads its modules once at start, so it holds the sources as of 22:08. My victim-selection edits (law `🪓️memory-safety/🟦️.ts`, loop, schema) are dated 21:04 to 21:05, so the running warden had them; its state file digest `97da132cae2bee38` equals the digest of the sources on disk (`hostWardenCodeDigestV1()`). A warden does restart on a changed digest (every `codeCheckMilliseconds`, the successor takes the lock through `--handover`). The gap: the digest covers only the files the schema `Sources` names, and `Sources` missed 16 direct imports of the warden (`🎫️gate/🟦️.ts`, `📏️decision/🟦️.ts`, `🧺️unmanaged`, `🍏️native-footprint`, `📖️texts`, the door and build policy JSON, the validator, the run record, the identity and termination modules, the gate contract and status). A change there never restarted a warden, so a warden could run old code next to new files. `Sources` now lists them, and a test (`🧪️tests/🧬️sources/🟦️.ts`: "every file that a source of the warden imports directly is itself a source") fails when a direct import of a warden file is not a source. Each edit to the law, the loop or the schema, mine included, now also restarts the warden: this docstring edit did.

**2. The evidence.** The records of 23:13 are one tick of the law (`backing-ceiling`, 15363 MB of compressed plus swapped memory on a 16 GB host, 94 percent, deficit 3.9 GB): it suspended two capCritical pool children (a pause frees nothing), then ended a foreign `git` read (533 MB), a `cargo build` (883 of 1549), a `cargo check` (355 of 1101) and a test run (1126 of 1549), because the set had to clear the deficit and the floor of the law (`max(128, 5 percent of the reach)`, tiny 320) lets all of them through. The records of 23:18 (`stage` 66 MB, `git` 394 MB, trigger `compressed`) are not the law: they come from the danger branch of the older ladder in `🟦️.ts`, whose candidates were every cancellable subject of at least `victimMinimumMegabytes` (64), however little it relieved against the deficit.

**3. The rule (both paths, written test-first).** A subject whose footprint is below a share of the deficit (law: `memoryReliefBasisPoints` 1000 of the capped deficit; ladder: `victimDeficitBasisPoints` of the deficit, at least `victimMinimumMegabytes`), and every subject of a kind in the new `memoryForeignKinds` (`foreign-git-read`: other agents' reads), is deferred behind all the others. It is ended only when the set together clears the deficit with it: when `freed + all deferred >= deficit` the deferred ones are ended in order until the deficit is cleared, otherwise none of them is. In the law the ranking also puts a foreign subject after every subject of ours (after last-resort). Vectors: four new cases in `🧪️tests/🪓️memory-safety/🔣️.json` written by the Python oracle (`🐍️.py --write`): the 340 MB subject skipped while two others clear a deficit of 4808; the same subject ended when the set clears only with it; the 520 MB foreign read last and skipped; the foreign read ended when it completes the set. The ladder has its own test ("relief efficiency", `🧪️tests/🟦️.ts`) and the ladder oracle mirrors the rule (`🧪️tests/🐍️.py`). Two stored expectations moved on purpose: the replay of the panic snapshot now ends the 4300 MB slice worker instead of a 650 MB eval (5.8 percent of the 11248 MB deficit), and the policy-value case "a victim minimum of 0 ..." also sets the deficit share to 0.

**4. The foreign reads.** What it frees: 365 to 533 MB each, 3 to 14 percent of the deficits; what it costs: an agent of the same machine loses a `git diff/log/status/show/blame` and retries it, usually into the same pressure. With the rule a foreign read is the last thing ended and only when nothing of ours can make up for it. I did not touch the outside SIGTERMs of a typecheck that end as "loan deadline exhausted": they do not come from the warden records (no cancel record of kind typecheck).

**A defect that the Rust test found in the TS holder as well.** `processChildrenTableV1` (TS) and `children_table` (Rust) listed the process table through a spawned `ps -axo pid=,ppid=`. That listing process is itself a running child of the holder, is in its own output, and declares no wait, so `hostTreeWaitsV1` saw one non-waiting leaf and read 0: on macOS a holder never lent its reservation in production (the gate tests inject the table). Both readers now leave the listing process out (its pid is the spawn result); the Linux readers scan `/proc` without a spawn and were not affected. Tests: "The process table that decides a lend does not list its own listing process" (TS gate) and `the_live_process_table_lists_the_real_children_of_the_caller_and_not_its_own_listing_process` (Rust).

## Follow-up: a request that asks less than its least was never admitted (verify starved 40 minutes)

Symptom: `repo tools verify rust` (command, interactive, fixed 670 MB, minimumMegabytes 1024) waited 2497 s with 1810 MB spare while newer cargo requests of 1549 to 1849 MB were admitted.

Cause (reproduced offline by replaying the live queue, grants and host sample through `evaluateHostCapacityV1`: verdict wait, reason `memory`): `scaleHostRequestV1` shrinks the reservation to the learned peak (670) but copied the declared `minimumMegabytes` (1024) unchanged, so the least the request accepts exceeded what it asked. `allotted(jobs)` demands `need(jobs) >= minimum`, which could never hold, and `shrinkable` (`minimum < need`) was false too: the request was neither admittable nor shrinkable, whatever the free memory. It was not class ordering, not a stale blocker and not parked on another reason. The newer requests passed because they carried no such contradiction.

Fix, two layers (callee first):
1. `📐️estimates` `scaleHostRequestV1`: the scaled `minimumMegabytes` is clamped to the scaled total.
2. `📏️decision` `minimumOf`: the least is clamped to the ask (`fixed + minimumJobs * perJob`) for every request, so a stored or foreign request with a contradictory least is admitted too.

Tests `🧪️tests/🍽️starved-minimum/🟦️.ts` (red before, green after): the live request from `🧫️fixtures/🔣️live-2026-12-09.json` is admitted; scaling never leaves a least above the total (4 declared shapes x 4 ratios); a sweep over 4 asks x 6 leasts alone on a host is always admitted. The 81 host-capacity test files and the gate/holder suites stay green.

Not changed: age priority itself. With the contradiction gone the old request fits and is first in order; the bounded-time guarantee (a request that fits is admitted) is now the sweep test. The running gate picks the fix up on its next restart (the decision file is a warden source).

## Follow-up: danger ended the release install build and a test run that stayed inside their grants (2026-12-09 02:44:39)

Records: `warden/cancelled/39543.8ec070a2.json` (cargo build release, 315 of 2264 MB) and `50104.c784e888.json` (cargo test idml, 300 of 1549 MB); alarms `trigger: compressed-ceiling`, host compressed 10535 MB (owned 8663), available 1623 MB, growth high. Note: the warden that did it ran before pid 56260 (it started 02:46:40, after the kills); the kills are from its predecessor.

What made danger true: the memory safety law (`🪓️memory-safety`), not the old ladder: the compressed memory of the host reached its danger ceiling (`compressed-ceiling` is raised from compressed memory alone once our share is above `memoryOwnedShareBasisPoints`).

Why these victims: the footprints are whole-tree (`megabytes` of a subject is its resident memory plus every process whose nearest subject it is, see `🛡️warden/🟦️.ts` classification, so the driver's RSS alone was not the cause; 315 and 300 MB are the real trees of fresh builds). The defect is the ranking: when the candidates together can clear the deficit (`cleared`) the subjects within their grants become candidates, and the order then was suspended, `over` (0 for both ungranted and in-grant subjects), then the YOUNGEST first (`elapsedSeconds` ascending, least sunk progress). A build and a test started 5 and 1 minutes earlier outranked everything of equal `over`, whatever their size next to the 2.3 GB shortfall; ungranted subjects were not ranked ahead of in-grant ones, and the deferral of subjects under 10 % of the deficit applied only after sorting, so it did not protect them from the later loop once the large ones were taken.

Fix (law of 2026-12-09, `🪓️memory-safety/🟦️.ts`): the ranking after critical, last resort, foreign and suspended is now tier (no grant 0, over its grant 1, within its grant 2), then the largest footprint beyond the grant (`beyond`: the whole tree for an ungranted subject), then the older rules. A subject within its grant is paused (`pauses`: `inside(subject)&&!dire`), never ended, until the host is dire (available memory below the danger line or swap exhausted); a paused subject stays paused (skipped while not dire) and its reservation can be lent. The relief-efficiency deferral stays on top.

Tests (vectors, shared with the Python oracle `🧪️tests/🪓️memory-safety/🐍️.py`, `--check` equal): four new cases in `🔣️.json`: the incident (two young in-grant builds untouched while an ungranted and an over-grant subject exist), tier order (ungranted, then over-grant by largest footprint beyond), only in-grant subjects are paused not ended, a dire host ends an in-grant subject. The warden test tree: 193 pass, 1 fail: the schema kind-cap test, because a peer removed the `cargo` cap (10240) from the schema kinds; not from this change.

Open: lending the reservation of a paused in-grant subject is the gate's lend rule (holder lending), not done by the warden; pausing frees no compressed memory, it only stops growth. The new warden code is loaded on the next sealed snapshot (the law file is in `Sources`).

## Follow-up: the per-kind cap test of the warden schema (cargo cap)

Evidence (read-only `git log`/`git show` on `🛡️warden/🧬️schema/🔣️.json` over its last 12 commits, and on the test): no commit ever carried `capMegabytes` on the `cargo` kind, so nothing was removed by a commit and no commit message mentions it; the committed test (`HEAD`) did not expect `cargo:10240` either. The expectation `cargo:10240` exists only in the uncommitted test of the working tree (a peer's pending change, together with the new victim test about "the small young cargo step"), while the schema of the working tree lacked the cap: schema and test were out of step, and no per-grant cap or other mechanism replaces it (the cargo grant protection is the `admission` 1536 plus the grant ladder, which do not bound a runaway cargo tree). The same test also pins cargo to `actions: ["cancel"]`, which a cap respects (a cap crossing of a non-critical kind is a report, then a cancel).

Decision: not a deliberate removal, so the cap is restored: `capMegabytes: 10240` on `cargo` (the same bound as the compile units it runs). Because a cap now rides on cargo subjects, 7 stored classification expectations of `🧫️fixtures/🔣️.json` gained `capMegabytes` (the independent oracle already derived it from the schema; the stored expectation was regenerated from the oracle output, never from the TS).

Result: the whole warden test tree, 194 pass, 0 fail.

## Follow-up: do the running warden and gate load today's fixes, and a 10-minute watch of the live queue (03:13 to 03:22)

Warden (confirmed): live pid 40505 started 03:11:15; its code `693f54a09f4ada90` equals `hostWardenCodeDigestV1()` of the files on disk now. My last edits to warden sources: victim tiers and pausing (`🪓️memory-safety/🟦️.ts`) 03:07:46, the schema cargo cap 03:11:01; the old warden ended itself on the digest change (`codeCheckMilliseconds` 60000) and the successor was up 14 s after the last source edit, so a source fix reaches the live warden within about a minute (bounded by the 60 s check plus the start). The relief rule (law and ladder) is in the same files. The test `🧪️tests/🧬️sources` pins that every file the warden imports directly is itself in `Sources`, so no source that decides can change without a restart. No mechanism fix was needed here.

Gate (finding, not changed): the gate has no daemon. Each waiting `repo` process evaluates `evaluateHostCapacityV1` in its own process with the code it loaded at its start (some from the live tree, some from `.cache/b/r/m/u/sealed/...`), so the starvation clamp (`📏️decision`, `📐️estimates`) reaches a request only when its process starts after the edit; a request that began waiting before it keeps its old verdict until it ends (the 40-minute `verify` waiter ran from 23:46). New requests since 03:00 all load the fix. The estimates file is not a warden source (the warden never imports it), the decision file is. A hot reload of the decision module inside a waiting process (digest of the two files every 30 s, dynamic import with the digest as query) would close this; it is a larger change in the gate wait loop and is left open as the next item rather than done without a test.

Watch (21 samples, one per 26 s, `repo capacity status` plus the warden state and its cancelled/pauses/suspensions folders):
- Grants: 4 to 7 running at any time (cargo 1 to 2 jobs, one `run` of 8 jobs, one `maintenance`); admissions came in bursts of cargo 1549 to 1791 MB right after the host fell back to normal pressure.
- Host: available 2.9 to 7.9 GB, pressure normal with 6 dips to `warn` of 20 to 30 s each (3.4 to 3.9 GB available, compressed 5 to 8 GB); the warden went to `guard` (trigger `pressure`) in those dips and back to `calm` in the next sample every time, never `danger`.
- Pauses and kills: none. `cancelled/` still holds only the two old records (39543, 50104), `pauses/` and `suspensions/` stayed empty, no alarm of level danger.
- Waits over 5 minutes: `IAQhk...` exec 4096 MB waited 643 s (spare at most 4008 MB: did not fit); `2dc0...` cargo 1549 MB waited 631 s, at 03:14:04 spare was 2728 MB and it was admitted within the next sample; `Idyp...` run 2048 MB waited 420 s with 4008 MB spare at 03:14:30 and was admitted within the next sample; `5e06...` cargo 1791 MB waited 308 s (spare 1745 MB: did not fit) and was still waiting at the end. Flag: `2dc0` and `Idyp` each had one sample (26 s) in which their request fitted the spare and they were already past 5 minutes; both left the queue in the next sample, so the wait after fitting was bounded by about one poll; their long wait before that was behind the exec of 4096 MB at the head, which is the fair-queue law, not a starvation. Spare is `available - floor - reserved`, it swings by several GB within seconds because compressed memory moves, so a fit is rarely stable for more than a sample.
- No request was found that fit for several samples in a row and was not admitted.

## Follow-up: a waiter decides with the decision code that is current (no hot reload)

Defect: every waiting `repo` process evaluated the queue with the decision code it loaded at its start, so a fix reached it only when it restarted (the 40-minute `verify` waiter kept the stale clamp).

Design: the admission decision is already a pure function of data (policy, host sample, ledger, queue with the arrival time of every waiter, clock). The waiter now compares the version of the decision code it loaded with the version on disk each poll and, when they differ, lets a fresh child process that loads the code on disk evaluate the same data; the verdict is for the same place and age because the whole queue travels in the input. The loaded code is used when the versions are equal or the disk cannot be read, and as the fallback when the fresh process fails or times out (10 s), so a waiter is never without a verdict and never holds stale logic longer than one poll.

TS: `🎫️gate/🔁️current-decision/🟦️.ts` (`hostDecisionStanceV1` rule, `hostDecisionVersionV1` = digest of the entry file and every file it imports by a relative path, transitively, cached by mtime and size; `evaluateCurrentHostCapacityV1`; `evaluateInFreshProcessV1`; `defaultCurrentDecisionPortsV1` where the code on disk is that of the workspace nearest above the cwd) and the child main `⌨️main/🟦️.ts` (stdin JSON in, `{evaluation}` out, touches no state). The gate evaluation at the admission lock now calls it (`options.decision` replaces the ports in tests, contract `HostCapacityOptionsV1.decision`). The paid-graph evaluation and the upgrade preview keep the loaded code (the fresh child answers the plain evaluation only).

Rust mirror: `🎫️gate/🚪️selection/current.rs` (`stance`, `Current`, `evaluate`, `process`: a fresh process fed the inputs on stdin) wired into `policy::pick` through `GatePolicy::with_current_decision`; the graph-plan evaluation stays local. The embedder supplies the version source and the fresh process (for the TS gate the child above).

Tests, test-first: shared vectors `🧪️tests/🔁️current-decision/🧫️fixtures/🔣️.json` from the Python oracle `🐍️oracle/🐍️.py` (30 pairs of versions, `--check` equal), TS `🧪️tests/🔁️current-decision/🟦️.ts` (5 tests: stance vectors; version follows exactly the imported files; a seeded queue whose decision code is rewritten mid-wait is adopted at the next poll through a real child process with arrival times 1000 and 2000 preserved; a broken child, a missing child and a timeout fall back; the live request that starved is admitted by the fresh process of the real decision code from the stale local verdict) and Rust `current.rs` tests (vectors, the same seeded mid-wait change, fallback, a real fresh process fed the queue on stdin). The 487 host-capacity test files pass; the warden sources closure test passes.

Limits: the policy travels as data from the waiter (a change of the policy file is read by the process that builds the policy; the version covers code, not the policy json); a waiter that runs from a sealed snapshot asks a fresh process on every poll while the workspace code differs from its snapshot (about one process start per poll).

## Correction: the current decision version comes from the sealed snapshot, never the live tree

The first version (previous section) digested the decision files of the live workspace: it would have run half-edited code of 50+ replicas and, because the live tree differs from any snapshot almost always, started a child on nearly every poll. Replaced.

Now: a process that runs from a sealed loader (`argv[1]` = `<store>/<entry key>/<loader>.loader.js`, `argv[2]` = the digest of its snapshot; `🔁️current-decision/🏛️sealed/🟦️.ts` `sealedRunOfV1`) has `loaded` = that digest; `current` = the digest in `<store>/<entry key>/current.json` (`sealedCurrentDigestV1`: one small file read per poll). Only a promotion moves that pointer; an edit of the live tree never does. A process that does not run sealed (live mode, tests) has no current snapshot and never asks. The fresh code is the decision file and every file it imports (relative imports, transitive) taken out of the snapshot `<digest>.json` (searched as bytes, never parsed: 52 MB), each checked against the sha256 it carries, written once per snapshot to `<store>/<entry key>/decision-<digest prefix>` with the evaluator program (`materializeSealedDecisionV1`; stale decision directories are retired after 10 minutes). The evaluator is one child per (waiter process, snapshot) that answers one JSON line per poll (`freshHostEvaluatorV1`), so a promotion costs one process start, not one per poll; it ends itself after 30 s idle, after a crash or a timeout it is not started again for 30 s (the waiter decides with its own code meanwhile). The vectors, the Python oracle and the Rust twin (`current.rs`, with the same stance on the same vectors and the same seeded mid-wait change) are unchanged: the version is an opaque string, here the snapshot digest.

Tests (`🧪️tests/🔁️current-decision/🟦️.ts`, 6 pass; 488 host-capacity test files pass): the stance vectors; sealed run and pointer read as data; extraction with imports, digest check, once per snapshot; the required one: 20 edits of a live tree and 21 polls start 0 processes, a new sealed snapshot is adopted at the very next poll with the arrival times 1000 and 2000 intact, 10 more polls start no further process (1 in total), the next promotion costs exactly one more; a snapshot that cannot run leaves the waiter with its own verdict and is not restarted per poll (1 start in 5 polls); the starved live request is admitted by the evaluator of the real decision code.

Live check (03:39 to 03:44, 20 samples of 12 s, the live tree and the store churning: 5 promotions moved the pointers of the entries, 0 to 1 waiters queued): 0 evaluator processes in the 18 samples outside my own positive control (the 2 samples with 1 evaluator are that control, below), no waiter ever started one. Caveat: waiters that were already queued ran code from before the feature was promoted (03:29), so this shows that churn alone starts nothing, and the positive control shows that a promotion starts one. Positive control on the real store: a process pinned to the previous digest of the cargo kernel (`b5e4440b...`) with the real policy and the live starvation queue: the first poll 115 ms (extraction plus one start) and admitted the request; 5 further polls 2 ms in total, 1 process in all.

## Backfill allowance (in progress)

* Finding: EASY backfill, the far-head yield and the soft barrier already exist and are tested. They did not help the live queue (a 4096 MB exec head waiting 567 s, three 1549 MB cargo requests waiting about 460 s, 2364 MB spare) because none of the running cargo grants nor the cargo requests carry a learned duration: the head has no shadow (no estimated release ever makes it fit), a head with no shadow keeps the strict reservation, and past `agingMilliseconds` the time rule of `hostBackfillVerdictV1` is off, so only the room beside the head after a full drain counts, which is smaller than one cargo request.
* Change (TypeScript `hostBackfillAllowanceV1`, used by `easyOf`, and the Rust mirror `backfill_allowed` in `📏️decision/🎫️queue/🦀️.rs`): when the shadow gives no verdict, a request that fits the room now still runs ahead of a non-`top` head if it is expected to end (learned duration, else `wait.backfillAssumedMilliseconds`, stretched by the margin) within `wait.backfillAllowanceMilliseconds` and the head waited less than `wait.backfillFreezeMilliseconds`. The head is therefore delayed by at most the freeze plus one allowance; from the freeze on the memory drains toward it. New optional policy fields (schema and shipped `policy.json`): allowance 600 s, assumed 300 s, freeze 900 s. `pinnedBuildPolicyV1` leaves the three out, so every earlier vector keeps its classic meaning.
* Not yet verified: tests (Python oracle, shared vectors, the live queue, the freeze bound, sweeps) and the Rust mirror run are pending; no live check of throughput done yet.

## Duplicate self-installs on a stale generation (2026-12-09)

Symptom: a dozen `repo run repo-mcp:install` door chains (each a native `repo cargo` parent, a bun door and a script child) lived at once, while `repo scheduler status` listed no install job, running or queued.

Why the dedupe did not hold:
- The key is fine. `scheduledKeyV1` returns `identity + "#" + sha256([identity])` for a machine-wide target and ignores the argv spelling, the caller and the fingerprint, so every spelling shares one lease.
- The native door bypasses it. Every stale `repo cargo` (`unadmitted`, `try_run`, the script-runtime drift path) calls `reinstall::heal`, which spawned its own `repo run repo-mcp:install` child. That child first promotes sealed snapshots and plans (30 s and more under churn) and reaches the scheduler only afterwards, so the single flight is not yet in force while the callers pile up. Callers that reached it later queued behind the first and, when it succeeded, ran again.
- A failed install (crate-size gate) was re-triggered by the next caller at once, because nothing remembered the failure.

Fix, in the Rust door before any child starts (`🔁️reinstall/✈️flight`):
- One advisory lock (`reinstall.lock`) in the installation root. The holder installs; every other caller waits on the lock, watching the active generation, cancellation and the declared maximum, then observes the holder's record (`reinstall-last.json`) and hands off or reports the same failure.
- The record keeps the source snapshot (bounded stat walk with the scheduler policy skip lists; a test pins the lists equal) and the result. A failure of an unchanged snapshot is returned to later callers for `failureBackoffSeconds` (900) without installing; a changed snapshot installs again.
- Tests (crate `semio-framework-repo-cli`, `flight`): 12 concurrent callers give exactly one install and all observe it; 8 concurrent callers on a failing install give one install and the same failure for all, a later caller on the same snapshot does not install, a changed snapshot does; a waiter follows a generation another process activated and a cancelled waiter leaves; the snapshot ignores build output and follows sources.

### Allowance test: the observed queue stays a vector (decision: expectation was wrong, code is right)

The first scene (spare 2364 MB, 4096 MB head waited 567 s, three 1549 MB requests, running grants of 2048, 1549 and 1845 MB without durations) was expected to admit nothing without the allowance. The decision admits exactly one request, with or without the allowance fields. Cause: the far-head yield (`farHeadBasisPoints` 7500, `farHeadMilliseconds` 300 s): the head is far (spare under 75 percent of it), has waited past 300 s, and the grants drain 5442 MB, so the head is reachable (7806 MB) with 3710 MB left after it; `need <= reachable - head` holds and a later request runs. That is the designed behaviour, not a bug: a far head yields while the drain still covers it. The live queue that stalled had less drain beyond its head (under head plus one request, 5645 MB), which is why nothing ran there; its running grants were not recorded in a fixture.

So the vector is kept exactly as built (`asObserved` in the allowance fixture, tested in TS and Rust under both the shipped and the classic policy: oracle-computed per policy: at 2364 MB one request ahead under both; at 3952 MB, where the head is no longer far (spare over 75 percent of it), the classic policy holds the line until `starvedMilliseconds` (1800 s) but the shipped allowance admits two requests ahead; at a head wait of 200 s the classic policy admits none and the allowance one. The allowance is not gated on the far or near class of the head: it applies to any head that cannot start, within the freeze bound) and the scene with one 1750 MB grant (reachable 4114 to 5550 MB, below head plus one request, no yield) is the additional case that isolates the allowance and the freeze bound.

## "memory broker has no growth port (unbound-checkout)" (2026-12-09)

Why: `growth_of` in the native cargo session asked `checkout::bound()` for the capacity policy and refused the whole launch as an internal fault when it was `None`. `bound()` is `None` whenever the process start directory has no paired checkout root (a snapshot root, an unpaired directory) or `checkout::of(root)` rejects the root: the compiled schema contract differs or the checkout policy is not admitted by the compiled readers (the stale installed binary against a tree whose host-capacity schema and policy gained fields, like today's allowance fields). The growth port only needs the memory facts of the policy and has a ledger-less port (`Unbooked`) for exactly the case without a ledger, so the refusal had no reason: the policy of the checkout was a precondition the port never required.

Fix: `growth_for(child, bound)` falls back to the policy this binary was built with (`checkout::embedded()`), so every launch has a port; only a missing executable remains an internal fault. Test `a_launch_from_any_root_has_a_growth_port_even_when_no_checkout_policy_is_bound` (session) covers the unbound and bound cases; unrun until the install lands (the stale binary refuses `repo cargo`).

## Live check, 10 minutes (2026-12-09, generation 1038e43a, shipped policy live)

Method: `live-check-sample.sh` took 20 `repo capacity status --json` samples 30 s apart. Each sample (host, grants, waiters, now) was replayed through the TypeScript evaluator under three policies: the shipped one (easy backfill and allowance), the classic one (allowance fields removed) and one without the easy-backfill margin. A replay is trusted only if the shipped policy reproduces the live decisions of the sample: 20 of 20 matched.

Result: 4 to 6 waiters and 4 to 8 grants in every sample, oldest waiter 48 to 226 s. The live gate admitted nothing in 19 samples and one request in sample 19; all three policies agree on every sample (0 admits, 1 in sample 19). So in this window there was no state in which a request fit beside a blocked head, and the allowance made no difference, neither harm nor gain. The rule is proven by the vectors (the observed 2364 and 3952 MB queues, the freeze bound, the sweeps), not by this live window; a window with a blocked head and a request that fits would be needed to show a throughput gain, and none occurred. The duration feed is live: waiters and grants in the samples carry `expectedMilliseconds` (for example 20 s for a waiting cargo request, 109 s for a running grant), so the shadow rule has what it needs.

Not measured: a "before" window under the old generation (the gate was stale for most of the session and cannot be switched back without affecting every agent); the replay under the classic policy stands in for it.

## A request waiting in the queue never expires for lack of capacity

- Defect: a TS parent with a fixed loan (typecheck compiler loan, graph slice reads) spawned a native child that queued in the Rust capacity gate. The gate never wrote the `[script] admission-wait` records, so the parent's deadline ran while the child was queued; after 28 minutes the typecheck died with "Original resource loan deadline exhausted".
- Rule: a deadline starts at admission. Waits of this process are credited by `beginAdmissionWaitV1`; waits of a child are credited from its `admission-wait` records. The native gate now writes them (`WaitRelay`, opened on creation when the parent set `SEMIO_ADMISSION_WAIT_RELAY=1`, closed on drop, so also on refusal and cancellation).
- Tests: Rust `a_native_capacity_wait_is_relayed_to_the_parent_deadline_clock_exactly_when_asked` (the rows equal `🧪️tests/wait-relay-rows.json`); TS `a parent with a short loan does not exhaust while a native child queues past that loan` (replays those exact rows from a child queued three times the loan; a child whose work, not wait, exceeds the loan still exhausts).
