# A machine's own tooling publication must not block the work of the fleet (2026-12-18)

Roots: `HC` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`, `PHC` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity`, `RE` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution`, `S` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed`.
Read first: `headroom-flapping.md` (open decision), `promotion-two-phase-reservation.md`, `sealed-promotion-latency.md`, `m07-m18-native-stage.md`. The last three were only in `.cache/f/lost/*-g1-server/` (a replica collision parked them), not in the ticket folder; I read them there.

## 1. Findings that shaped the design

1. **The decision was a class rule hidden in a flag.** `decideHostCapacityV1` held the lent class back through `localWaits` (every waiting request except `lent` and `speculative` reserved its drained need against lent) and, a second way, through the queue barrier (`blocked`/`reserved`/`waits`/`heads`). Both had to be switched off for one class, not just the first.
2. **Light lane + floor make the full size almost unreachable on a mini.** The 5120 MB request needs `available >= 3276 (floor) + 1024 (light lane) + 5120 = 9420 MB`. Over the 548 mini polls (idle, at most one run) available memory was p10 6702, p25 7176, p50 7602, p75 8023 MB: 5120 MB fits in 0.4 % of polls, the learned 4435 MB in 6.8 %, a 4587 MB cap in 5.5 %, 2048 MB in 100 %. Right-sizing the reservation alone cannot make the publication run on a mini; it needs to be able to degrade, and it must not block anything while it waits.
3. **The machine's idle override already grows an upgrade partially.** A quiet freshness check whose upgrade cannot fit is admitted with what is free when nothing else of ours runs (live trace: `reservation grown from 256 MB to 3540 MB of the 5120 MB it asked for`). A plain (non-phased) request has no such path: it waits for the override after 120 s.
4. **The two-phase reservation was clobbered in the live tree.** `reserveRootCommandCapacityV1` in `PHC/🟦️.ts` had lost `quietMegabytes`, `learn` and the `admission`/`upgrade` lines (HEAD still has them; another lane's concurrent write won). Every standalone start then asked for the full 5120 MB at once. I restored exactly those lines (the diff to HEAD no longer shows them); the check/upgrade split works again (real-gate test).
5. **`Grant.priority` is a closed enum** (`batch|interactive`): a `background` request is recorded as `batch` in the grant row, like `speculative`.

## 2. Design

### 2.1 Policy (schema first): `HC/🧬️schema/🔣️.json`, `Protocol.classes`

| class | holds back (reserves its need against) | raises the queue barrier | may head the line |
|---|---|---|---|
| `top`, `interactive`, `batch` | `speculative`, `lent` | yes | yes |
| `background` (new) | `speculative` | no | no |
| `speculative` | none | yes | no |
| `lent` | none | yes | no |

`Request.priority` gains `background`; `Protocol.priorityClasses` too (`SEMIO_HOST_CAPACITY_PRIORITY=background` is accepted). `priorityOrder` already placed `background` after `batch` and before `speculative` and `lent`. Existing classes keep their old behaviour exactly (the vectors prove it; see 3).

Code that reads the table:
- `HC/📏️decision/🟦️.ts`: `hostClassRuleV1(priority)`; `refuse` adds a waiting request's need to every class it holds back (`heldNeeds`, per class, replacing the two booleans `localWaits`/`localNeed`); the lent and speculative check reads `heldNeeds`; the barrier writers (`waits`, `hold()`, `blocked`, `reserved`, `heads`) and `headable` read `raisesBarrier`/`headsLine`; `background` is also treated as batch for the deadline, the idle lend and the class named by the environment.
- `HC/📏️decision/🎫️queue/🦀️.rs`: the Rust twin (`class_holds_back`, `class_flag`, `held_needs`), same table from the regenerated runtime subset `HC/🧬️schema/🗜️runtime/🔣️.json`.
- `HC/📐️estimates/🟦️.ts` (`hostRequestPriorityV1` keeps a background request background), `HC/🎫️gate/🟦️.ts` and `HC/🎫️gate/📜️receipt/🦀️.rs` (grant row `batch` for `background`).
- `RE/🌡️load/🟦️.ts`: the agent's headroom is the same single decision; the refusal facts name as blocker only a waiter whose class holds back `lent`. No second rule in the agent.

Who is `background`: `S/🔁️promoter/🎟️capacity/🟦️.ts` asks in `background` when the process is a detached promotion (`SEMIO_SEALED_BACKGROUND_PROMOTION=1`, set by `backgroundPromotionEnvironmentV1` for the group promoter and the refresh worker; helper `backgroundPromotionV1` in `S/🚦️trampoline/🌡️background/🟦️.ts`). A promotion a command waits for (start of a user command, explicit `SEMIO_REPO_SEAL=promote`) stays `batch` and keeps its precedence. The existing speculative stage reservation (`withBackgroundPromotionCapacityV1`, 4096 MB) was already non-blocking.

### 2.2 Size: `S/🔁️promoter/🎟️capacity/📐️size/🟦️.ts` (`publicationSizeV1`), rules in `S/🔣️.json` `promotion.verify.publication` (schema `S/🧬️schema/🔣️.json`, type in `S/🟦️.ts`)

`size = min(max(learned, stopped), cap)`; `learned` = largest of the newest 16 completed publication peaks + min(10 %, 512 MB), or the flat 5120 MB before the machine learned one; `stopped` = largest of the newest 16 footprints of runs the memory guard had to stop, taken as they are (no margin, so a stop never multiplies the next reservation: that was the 5120 -> 6555 growth); `cap = min(28 % of physical memory, host ceiling 8192)`.

| 16 GB mini | size |
|---|---|
| unlearned (flat 5120) | 4587 MB (capped), segment 2048 |
| plateau 3754..4031 MB | 4435 MB |
| polluted by a stopped 6555 MB | 4587 MB (capped) |
| 32 GB coordinator, unlearned | 5120 MB |

The stopped runs are stored in their own class `command:tooling-publication-stopped` (so the publication class holds only completed peaks); a segmented run teaches nothing.

### 2.3 Degrade instead of waiting for ever (`degradingV1` in the same capacity module)

- **Explicit/plain publication** (`SEMIO_REPO_SEAL=promote`, refresh worker): full size until `degradeAfterMilliseconds` (20 s), then the segmented size (2048 MB), then the typed refusal `SEMIO_PUBLICATION_DEFERRED` after `deferAfterMilliseconds` (300 s). A user cancel ends the wait with its own reason, not the deferral.
- **Phased start** (a freshness check that finds a promotion due): the upgrade is fair-queued as before and the machine's idle rule grows it partially; the deferral bound applies. `due.mode()` answers `segmented` when the grown reservation is below the size.
- **Segmented mode** (`S/🚦️trampoline/🧲️group/🟦️.ts` `entrySessionV1`, used by the group promoter and `promoteGroup` of the trampoline): one entry at a time with its own read generation, released after the entry (full mode shares one generation per round so the captures agree).
- A deferral makes the start run on the snapshot it has (non-current commands) and the background promoter asks again; a `current` command stops with the refusal (message in both languages).

## 3. Tests (language-agnostic vectors + independent oracle)

| Test | What it proves | Result |
|---|---|---|
| `HC/🧪️tests/🫥️background-class/🟦️.ts` + `🔣️.json` (1456 worlds) + `🐍️.py` | the class table; every world equals the Python oracle (classes read from the schema); a waiting `background` never gives `queue-order` to `lent` (>200 worlds); batch/interactive still do; background holds back `speculative`; 16 GB mini 5120/6555 MB; no barrier, no head of line; `--check` freshness | 5 pass |
| `HC/🧪️tests/🫥️background-class/🦀️.rs` (registered in `HC/📏️decision/📦️packages/🦀️rust/Cargo.toml`) | the Rust queue decides the same 1456 worlds (Rust answers `memory` where TS answers `never` for a request no host could carry: a divergence that exists at HEAD, normalized in the test) | passes; compiled standalone in a scratch crate (`~/.cargo/bin/cargo`, nightly-2026-07-20) because `repo cargo` ends with `Compiler partition custody refused: Unavailable(Identity)`. The old Rust file (HEAD) also reproduces the vectors of the old classes (448 worlds, 0 mismatches), so the change is additive |
| `S/🔁️promoter/🎟️capacity/📐️size/🧪️tests/size.test.ts` + `size.json` (48 sizes, 8 rungs) + `size.py` | size and rung vs the oracle, vs a SQLite model, the 16 GB cases, no compounding over 10 stops, floor fit | 7 pass |
| `S/🔁️promoter/🎟️capacity/🧪️tests/degrade.test.ts` | background by port and by environment; learned size from a real store; plain publication degrades to the segment and deferral; phased growth, partial growth is segmented and teaches nothing; cancel is not a deferral | 10 pass (phased 5, memory 4, contract 7 unchanged and green) |
| `S/🚦️trampoline/🧲️group/🧪️tests/segment.test.ts` | one generation per round in full mode, one per entry (released) in segmented mode | 2 pass (group suite 10 pass, `foreground-capacity` 11, `group-refresh` 3) |
| `RE/🧪️tests/🫥️publication-headroom/🟦️.ts` | an idle 16 GB mini with a waiting 4587/5120/6555 MB publication keeps `headroom`, `queued:1`, state idle; batch/interactive do not; memory still checked; **real gate**: a publication waiting as the upgrade of its check or as a plain request, in the real queue files, does not refuse the lent unit as `background` and does as `batch` | 3 pass |
| unchanged and green | `🫧️headroom-hysteresis` 5, `🔥️cpu-headroom` 3, `🧯️rejected-report` 1 | pass |

**Not caused by this work (identical with and without the change):** the 34 failing top-level `HC/🧪️tests/*.test.ts` and the sub-suites (I ran all of them against a scratch copy of the module with my decision edit reversed: identical failure sets; the only diffs were load timeouts and a path-dependent toolchain test); `RE` `🏋️unit-admission` 6, `🧿️refusal-facts` 2, `🔎️why` 2, `🌐️fleet` 7 (the fleet ones are scheduler start-up timeouts under load 60); `HC/🧪️tests/🧳️lent-backfill` 1 (its oracle still says `memory` where the decision says `never`); `S/🚦️trampoline/🧪️tests` 12 (pin custody, failed door, scheduler controls: other lanes).
Typecheck (`repo typecheck --local --no-importers`, 13 to 16 files, 13 to 15 minutes each under load 60 to 70): the first run found 13 errors; mine were `size.test.ts` (literal union) and `🧲️group/🟦️.ts` (`due` type), fixed. The second (13 files) found 6: two in `degrade.test.ts` (a stub type and an `undefined` in a `toEqual`), fixed and re-checked with a scoped `tsc` of that file and everything it imports, which names no file of this change; the other four are `S/🚦️trampoline/🟦️.ts` (100, 166, 187) `ImplementationModeV1` (`let mode` assigned string literals, another lane). Other lanes' errors the same graph shows: `HC/🎫️gate/🟦️.ts(564)` `headroomMegabytes`, `PHC/🟦️.ts(255, 629)` `SEMIO_HOST_CAPACITY_PLAN` and `cargoPlanInWorkerV1`, `S/🚦️trampoline/🌡️background/🟦️.ts` declares `backgroundRefreshCommandV1` twice. The `repo typecheck` of the final text of `degrade.test.ts` was not repeated (the scoped `tsc` stands in for it).

## 4. Evidence: replay of the live poll windows (`🗑️generated/headroom-replay-publication.ts`)

The script rebuilds, for each recorded row of a mini (not m04, m08, g1-server), a host view whose spare equals the recorded `freeMegabytes`, puts the recorded blocker (a `command` of 5120/6555 MB) into the queue as `batch` (old) and as `background` (new), asks the real `evaluateRemoteExecutionAdmissionV1` for the 256 MB lent unit and feeds both through the hysteresis latch. The old rule reproduces the recorded verdict in 519 of 520 (window 1) and 465 of 476 (window 2) rows, queue-order in 100 of 101 and 53 of 56: the reconstruction is faithful.

| window | no-headroom polls (latched, old -> new) | flips | machines with headroom per poll |
|---|---|---|---|
| 1 (40 polls) | 86 -> 11 | 9 -> 4 | min 9 -> 12, mean 10.8 -> 12.7 |
| 2 (39 polls) | 49 -> 4 | 7 -> 2 | min 9 -> 10, mean 10.7 -> 11.8 |

m07: 11 -> 0 (window 1), 0 -> 0 (window 2). m12 (5-6 waiting `command` requests of 5120 MB, 40 of 40 polls refused): 36 -> 0 under the assumption that all of its waiters are publications (they are the 5120 MB first request and its peers; I cannot read their classes). What remains are genuine `memory` refusals (spare under 256 MB: m03, m14), which are correct.

## 5. Live state and what is open

- **Promotion is not done by me.** Every machine runs the `explicit` rule: the live tree has 46 unpromoted changes (first: `HC/🎫️gate/🟦️.ts`), they "reach no command until a landing or `SEMIO_REPO_SEAL=promote`", and a forced promote would publish everyone's pending edits (also the broken `⚡️caching/🦀️cargo/🎯️need` import that blocked the promoter at 03:50). I did not force it. Delivery: promote on g1-server (`SEMIO_REPO_SEAL=promote repo ...` or the landing) and on the workers; the workers' sealed implementation is what their agents run.
- **Live baseline (still old code), polled with `headroom-poll.ts` 29 polls x 15 machines at 5 s:** m07 idle with headroom in 29 of 29 (no waiter at that moment); m12 refused 29 of 29 (5 to 6 local requests, the first a `command` of 5120 MB), m16 24 of 29 (one `command` of 5120 MB), m02/m03 `0 MB are free above the floor` (genuine). After promotion the check is: `bun 🗑️generated/headroom-poll.ts 40 5000 > after.jsonl; python3 🗑️generated/headroom-summary.py after.jsonl`: m07, m12 and m16 must stop naming a local `command` request as the reason; a refusal that remains must be `memory`.
- **The segmented mode is plumbing plus a hypothesis.** One entry at a time with a released generation should keep the footprint near one entry (about 1.1 GB for a no-op entry, per `sealed-promotion-latency.md`) instead of the 3.9 to 4.0 GB of the shared generation, but I could not measure it: the cold profile (`🗑️generated/promo/segment-profile.ts`, isolated store, 10 entries) was refused by the promoter because of the other lane's missing import above, and the machine ran at load 70 (the single capture reached 400 MB RSS in 480 s). Measure it with that script on the first promotable tree (`run-segment.sh`); if it does not lower the peak, raise `segmentMegabytes` (the guard stops a run at reservation + 512 MB).
- **Trade-off by design:** a `background` publication queues behind lent work. Under continuous lent load on a worker it can wait (the deferral ends it after 300 s, the promoter asks again after the 120 s debounce), so a saturated worker keeps older tooling until it has a gap. Aging a background request into `batch` after a long wait would bound the staleness; not done.
- **Full size is rarely granted on minis** (section 1, point 2): they will mostly run `segmented` (2048 MB needs `available >= 6348 MB`, true in all 548 polls). If the full size should be reachable, the light lane (1024 MB) or the cap would have to change; I left both.
- **Another lane clobbered `reserveRootCommandCapacityV1`** once already (restored here). It is the same last-writer-wins hazard as `m07-m18-native-stage.md` describes; `HC/🧪️tests/🚪️root-command/phased.test.ts` (2 pass) guards it.

## 6. Files

Changed: `HC/🧬️schema/🔣️.json`, `HC/🧬️schema/🗜️runtime/🔣️.json` (regenerated), `HC/📏️decision/🟦️.ts`, `HC/📏️decision/🎫️queue/🦀️.rs`, `HC/📏️decision/📦️packages/🦀️rust/Cargo.toml`, `HC/📐️estimates/🟦️.ts`, `HC/🎫️gate/🟦️.ts`, `HC/🎫️gate/📜️receipt/🦀️.rs`, `PHC/🟦️.ts` (restored quiet admission), `RE/🌡️load/🟦️.ts`, `S/🔣️.json`, `S/🧬️schema/🔣️.json`, `S/🟦️.ts`, `S/README.md` (EN, DE), `S/🔁️promoter/🎟️capacity/🟦️.ts`, `S/🚦️trampoline/🟦️.ts`, `S/🚦️trampoline/🌡️background/🟦️.ts`, `S/🚦️trampoline/🧲️group/🟦️.ts`, `S/🔁️promoter/🎟️capacity/🧪️tests/{🟦️.ts,phased.test.ts}`, `headroom-flapping.md` (pointer).
New: `HC/🧪️tests/🫥️background-class/{🟦️.ts,🐍️.py,🔣️.json,🦀️.rs}`, `S/🔁️promoter/🎟️capacity/📐️size/🟦️.ts`, `.../📐️size/🧪️tests/{size.test.ts,size.py,size.json}`, `.../🎟️capacity/🧪️tests/degrade.test.ts`, `S/🚦️trampoline/🧲️group/🧪️tests/segment.test.ts`, `RE/🧪️tests/🫥️publication-headroom/🟦️.ts`.
Ticket scripts (keep): `🗑️generated/headroom-replay-publication.ts`, `🗑️generated/headroom-code.ts`, `🗑️generated/promo/segment-profile.ts`, `🗑️generated/promo/run-segment.sh`. Outputs to delete at close: `🗑️generated/publication-typecheck*.txt`, `headroom-now.jsonl`, `segment-*.json|err`.
