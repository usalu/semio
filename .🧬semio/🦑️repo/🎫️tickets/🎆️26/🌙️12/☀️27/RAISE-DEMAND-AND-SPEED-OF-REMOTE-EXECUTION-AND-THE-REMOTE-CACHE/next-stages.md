# 🧭️ Next stages of this ticket (27 December, 20:45)

**Rule since 27 December, about 22:45, m18 added 28 December, 00:05 (main session, passed on by worker-readiness):** no jobs of ours to g1-m14 and g1-m18, so no `--on any`; name a fixed worker with room. A frozen tree lies below `.cache` there. Ends when the user has copied it.

| Stage | State |
|---|---|
| `refusal-reason-stage` | hub check running (type check green 20:22) |
| `membership-two-owners-stage`, `membership-absent-stays-stage` | hub check queued |
| `refusal-evidence-stage` | check stage `rce-evidence-check-stage` and list ready |
| `gc-publishes-provenance-stage` | written; needs `lane-hold-unreadable-stage` and `lane-torn-origin-stage` of lean-builds first |
| unreadable pins | not begun; base it on live AFTER group 1d of fast-landings. `🪪️identity/🟦️.ts`, `loadPins`: a missing file means first sight as today, an unreadable or torn one refuses and says so. fast-landings rebases `fleet-absent-stage` on it |
| the places that build a cache path themselves | not begun; `🧩️image/🟦️.ts` 256 and 264 on top of lean-builds' lane stages |
| digest of the test file sent to the worker | not begun, see `replica-cut-age.md` |
| `status-contract` test calls a function that does not exist | not begun |
| anchor and receipt for `r`, anchor for `p` | on hold until mesh 41 is installed on the hub, then the word of the main session |
| `hub-keeps-more-free-stage` | being written; landing tomorrow with more than 45 GB free, hit rate one hour before and after |
| `busy-image-is-an-answer-stage` | first hub check red: source-cut "no receipt is skipped" was OURS (green on live, 9 of 9), repaired; `📥️queued` (3) and `📥️phase` (1) red on live too, one more `📥️phase` only for a missing ticket file. Needs a second hub check, on top of `cache-gc-unknown-stays-stage` (same text file) |
| roster of non-waiting maintenance | not ours, no owner: `♻️recovery/📦️install-scratch/🟦️.ts` has 2 undeclared sites, `📥️inputs/💾️storage/🟨️.mjs` 3 where 2 are declared |
| `store-cap-counts-the-store-stage` | being built, on top of `hub-keeps-more-free-stage`; see `why-a-worker-does-not-shrink.md` 1 and 2 |
| `image-gives-space-back-stage` | read by me, frozen (10 files); next: supervised run of `👟️kick` and `🔗️attach` tests through `repo stage test`, list of images before and after |
| `image-gives-space-back-call-stage` | after busy and image stage: the call from `repo cache gc`, whole and `--idle` (the sidecars start `--idle` about once an hour with its output thrown away; the 20-minute class `cache-images` runs the whole `gc` and its lines stay in the log) |
| `gc-steps-stand-alone-stage` | written, 7 of 7 in scratch, hub check open; after the busy and the store-cap stage: a real failure of `nx-tooling`, `test-runs`, `graph-inference` or a build backend no longer takes the later steps along |
| exit of the clean-up | open question: `cargo`, `remote-execution`, `remote-cache`, dependencies and Bun cache can fail with exit 0 and only a line |
| `cache-gc-unknown-stays-stage` | **LIVE 27 December 23:27:19** (7 files). Hub: new test and main test green; reds in budget (1) and pressure-adoption (4) are on live too (own comparison); the status case was the old fixture, green with the landed one in scratch. Open: type check of the corrected new test, `🔮️sqlite` on the hub, arrival on m14 |
| `scheduler-drain-mark-stage` | read; 12 of 12 in scratch, 7 red without; 16 files; hub check with `offload-honest-peak-stage` (list `drain-tests.txt`); when live, set for `g1-m14` and `g1-m18`, 24 hours |
| `disk-recovery-unknown-stays-stage` | written, green in scratch: the two callers outside the mesh keep unknown folders below `.cache`; hub check together with `cache-gc-unknown-stays-stage` |
| `removal-stops-at-mounts-stage` | written, 8 of 8 in scratch, to be read by me; shares the runner and the ledger texts with stage 3 and the busy stage: a unit with a mount or a birth claim inside is kept (this protection was lost) |
| `native-undeclared-test-stage` | to be written: tests only, the old file does not load on live |
| `cache-gc-unknown-stays-2-stage` | READY 28 December 00:30. Type check 0 new; tests: 1 of 1, 18 of 18, `🥀️strays` 4 of 5: one case ran into its limit of 120 s, case and function unchanged by the stage; in scratch live and stage 5 of 5, twice each, in turn |
| `cache-gc-unknown-stays-3-stage` | morning bundle (main, 28 December 02:05: somebody builds in `~/.l/raster` on m18); being rebased on `rce-m18-check-stage`, with the test `raster` beside an old `st-…`; second hub check with drain mark and honest peak |
| uploader ended after 4 h | by reading (lean-builds): `startUploaderV1` passes no `--parent`, so the mesh command `end-orphans` treats a detached uploader older than 4 h as an orphan; the queue stays, a transfer under way is cut off. Later: pass `--parent`, or a sign of life the mesh accepts |
| hub refuses its own class `cache-images` | every 20 min at least since 20:56, `unknown-class`, although the text lists the class; at `🧺️fleet-collect/🟦️.ts:219` the hub has no collector for it. Intended or not: not known; the text is misleading either way |
| `tests-keep-out-of-home-stage` | written, read; proof in the sandbox: main test 34 of 34, a planted old entry in the made-up home stays; hub check together with the image run (`rce-image-check-stage`) |
| stage folders `st-…` below `~/.l` | covered on live by `land-overlays` (recognises them by `toolOverlayV1`, older than 3 days beyond the 2 newest); not by the ledger, so the unknown-stays stages change nothing. `overlay-collector-stage` (lean-builds) makes the removal safer, not earlier, and has NO rows `stage-overlays` (my earlier note was wrong). Test: `our-stage-folders-still-go-stage` |
| an unplugged disk counts as a vanished checkout | live, by reading: `landCheckoutGoneV1` (overlay sweep of `repo land`) and `snapshotPruneOrphansV1` remove the build folder below `~/.l` when the checkout's path is missing; same rule as in stage 3, with lean-builds |
| `offload-honest-peak-stage` | begun (found by lean-builds): a compile step without a known peak travels with 0 and the worker reserves a flat 2,048 MB; the gate's hints know 24 crates above 3 GB, 19 of them without a peak in the hub's unit cache. On top of the drain mark |
| `rce-m18-check-stage` | in the queue since 01:18: image stage, guard, busy, call; to be landed as one |
| cache server and scheduler die with the daemon | 28 December: the watchdog ended the hub's daemon at 02:17:10; the cache server's log goes on to 02:19:10, starts at 02:20:44, serves at 02:21:06. They have nothing to do with a pack read slowly. Who starts and ends them lies probably below `🧷️sidecars`/`🥾️entry` (lean-builds); mine: the start of the cache server, about 20 s |
| `mcp-poll-admits-on-change-stage` | being split off; aim noon, before `mcp-light-front-stage` |
| MCP server lets go of `products` | later: verified private copies of the models, with an owner and a clean-up |
| an AI session's server never compiles at its start | main's wish, 28 December: takes the finished program from the shared cache, else the last one it has, with a notice; one machine with room builds for all (also mine, agreed with lean-builds): only when the text has been quiet for some minutes, a session wants it, and nothing else needs the memory; never at every change. lean-builds: why the crate is so large and which dependencies change so often. After `mcp-light-front-stage`, in the preparer. `semio_os_mcp_plugin_runtime` needs up to 9 GB; no result of it in the hub's unit cache |
| large steps wait for room | later, on top of `offload-honest-peak-stage`: from 6,144 MB a step always queues and waits up to the claim window (30 min) for a machine with room, the one with the most free memory first, before a small sender compiles it at home |
| `slow-answer-is-not-a-miss-stage` | 26 files, types clean, 17 of 17 own tests; doubles: at 4 and 8 s 10 of 10 hits instead of 0, at most 10 requests instead of 40; open: a server that never answers (pause after several in a row), my reading of the changed source, hub check (18 files without Cargo); afternoon |
| old type error in `🧹️cache-gc/🧪️tests/🟦️.ts`, line 551 | small repair after `cache-gc-unknown-stays-3-stage` has landed; with lean-builds' new `🪣️stage-sweep` test both files are then clean |
| `compiler-volume-reborn-when-idle-stage` | text final 28 December about 05:00 (10 files); an interrupted rebirth is finished by the next command (real cancelling after the removal cannot be ruled out without a change in the routing); open: my reading, type check, hub check; `published` (160 MB on the hub) waits for the main session's word; carries `cargo/home/bin` and `components/build-telemetry` across, never touches a published program in use |
| `refusal-evidence-stage` needs new bases | after the drain mark: `🗓️scheduler/🟦️.ts`, `🔌️client/🟦️.ts`, `🩺️failure/🧬️schema/🔣️.json`; then build `rce-store-check-stage` anew |
| clean-up ends with code 1 over test leftovers | about 30 leftovers below `.cache/scratch/*-process-*/` (`so-*`, two `dep-purge-*`, one `member-providers-store-*`), made read-only by tests that do not take that back; repair the test, and let the clean-up name such a folder without failing as a whole |
| `compiler-volume-wait-repeats-stage` | final (9 files), 0 new type errors; hub check 05:56: 7 of 9 files green, 2 not verified (`tracked-checkout`) |
| `prerequisite-wait-repeats-stage` | written and read 28 December 05:57 (6 files, on top of the wait stage): covers raster's case; both are being joined into `builds-wait-on-for-compiler-room-stage` for the landing |
| idle clean-up never reaches the give-back | found 28 December 05:54: the runs of 05:38 and 05:50 end with 0 after "Remote execution worker home"; six earlier ones too; cause being looked for, `idle-clean-up-reaches-the-end-stage` |
| plain `repo cargo` waits on for room | later: lane and registry inputs inside `retryRetainedArtifactV1`, builds only |
| `compiler-volume-clears-before-waiting-stage` | PARKED, do not land: on the hub it would judge 0 folders and free 0 GB (the 170/49/1,499 reported before were an artefact of the measuring: ledgers of different lanes merged in the copy). Comes back only if `count-ledger-folders.py` shows a use on a machine with a full volume |
| `mcp-light-front-stage` | read 28 December 06:37, well built; held: does each restart of the preparer build (up to 9 GB per publication and session)? then hub check, real trial with the main session's word |
| `builds-wait-on-for-compiler-room-stage` | 14 files; hub check 28 December 06:17: 22 of 27 files green, 2 not verified, 3 red as on live; 2 new type errors in its own test repaired, type check repeated |
| three old reds on live | `📥️dependencies/🧪️tests/🟦️.ts` ("scheduler cold bootstrap …"), `🧩️driver-stages/🧪️tests/stage-custody.test.ts` (3), `📦️model/🧪️tests/💽️failure` (1): red with live's text as well |
| `membership-private-manifest-stage` (3 files, after both membership stages) | in the queued check. Despite its name it holds only this: a package whose named workspace has not arrived enters no member list. The private manifest itself is a design: `build-on-a-lagging-machine.md` |
| focus stays local | WAITS for the next native binary: the focus never arrives today. `repo cargo` passes `focus: &[]` (`🛤️session/🦀️.rs:746`), the TypeScript build `focus: []` (`🎟️admission/🟦️.ts:1355`). First hand it on (Rust), then the rule in the unit cache: not offered to the fleet while the local admission grants the memory, else to the fleet; crate names have underscores, package names hyphens |
| six older stages (unit-timeline, cargo-need, gate-submitted, remote-lock-schema, cargo-handover, live-reds-remote) | to be rebased on `refusal-reason-stage` once it is live |

**20:50:50: `refusal-reason-stage` is live** (43 files). To do: time of the scheduler's renewal (`watch-scheduler.py`), table one hour later (`refusals-table.py`; before, 17:00 to 20:50: free 3 of 13 ran, tied 1 of 26, nobody waited in the queue), repeat of the two test files (in the membership check).
# Stages to come (from 29 December, afternoon)

| What | Why | First test |
|---|---|---|
| Marks per machine AND class | a class is held for all machines or none: m10's swap closed all of m10 | a class held on one machine leaves the others open and that machine open for compile jobs |
| `--by` compulsory for marks, with the session's name | the default is the account name; "set by ueli" on m14 could not be told from the user's own | a mark without `--by` is refused, in both languages |
| Only the process with the cache's role cleans up the shared store, or it hands over on new code | pid 20428 cleaned by the rules of 08:14 until 12:55 | a second process with an older rules file on the same store removes nothing |
| One mark for free disk | 28 GiB (cache limit) and 6 % = 55.58 GiB (upkeep `relieve-volume`, about 50 starts a day, frees almost nothing) contradict each other | on a volume between both marks no upkeep starts |
| Kind of request in the timeout counter (question, download, upload, "already there?") | 1.4 to 3.9 timeouts for 100 questions, kind unknown | each kind raises its own count |
| One waiting question instead of one every 600 ms for a test's live output | suspected source of about 13,000 empty questions an hour through the scheduler; NOT proved | a silent test of 60 s asks fewer than ten times |
| `younger-record-wins-stage` (written, 121f04df84a0) | an older agent overwrites the code record of the younger | in the stage |
| One index file for the local unit cache | 3,639 small files are read one by one at each start | the same entries from one file |

## Written on 29 December, afternoon

| Stage | Files | Checksum | State |
|---|---|---|---|
| `relieved-agent-ends-stage` | 2 | 1cff0eaf41af | tests green; types in the joint run; next tool batch |
| `younger-record-wins-stage` | 2 | 121f04df84a0 | waits until `📇️code-record` changes for another reason |
| `one-host-cleans-stage` | 6 | b6a6b92c1f44 | tests green; types not run; after `store-counts-blocks`; target 30 December |

**Old weakness under load:** `🛰️sidecar/🧪️tests/💓️supervised` (5 tests with short real times). Ten runs each, alternating, load 42 to 62: today's text 3 of 10 fully green, the stage 6 of 10. Three of its five tests turn red. `🗄️cas/✂️slice` "the automatic host collection…" was red once in four runs.

## Keep what was dear to build (question of the main session, 29 December, 15:15)

- **Today:** `planRemoteCacheBlobBoundV1` drops by tier (stale, undeclared, declared), then by `keepValueV1`: weight (reused or not), halved for every half-life since the last read, divided by the bytes. The compile time is not used.
- **Proposal:** the upload carries the measured compile time; the weight becomes seconds saved per megabyte; reuse and half-life stay.
- **Before building it:** replay today's evictions (`.retention/evictions.jsonl`: key, size, reason) with the compile times of the units from the machines' own event logs, and compare the seconds lost under both orders.
- **Why now:** from 14:00 to 15:00 the cache dropped 27,422 entries for lack of room; 16 of 100 misses had once been stored (2 of 100 at noon).
- **Found 15:15:** `costMs` stands in the manifest of every compiled unit (first output of the action result); the server never reads it. 1,805 units hold 3.6 of 4.1 GiB; median life 14 minutes; seconds per MiB 0.25 / 1.26 / 9.2 (5, 50, 95 %).
- **Trace** for the replay: `cache-trace.py`, 29 December 15:15 to 30 December 10:00, `rce-logs/20261228/cache-trace.jsonl`.

## The bound of the index and the count of the store (29 December, 15:40)
- **Refuted:** "what the index drops counts as held until the next clean-up". `remoteCacheBoundV1` leaves unreferenced and expired bytes out; the written bound equals cap − fixed − max(25 % of the cap, young) within 0.2 GiB (four readings, 15:36–15:38; fixed 5.98 = 5.74 held by the hub's unit cache + 0.24 leased).
- **Measured once:** the cap is `usage.json` + free disk − 28 GiB. `usage.json` is taken at the end of a scan and does not grow with writes, the free disk is read fresh. 15:39:51: counted 8.11, really 9.06 GiB (all 43,891 objects). So 0.95 GiB missing in the cap, about 0.7 GiB in the bound (it was 3.2).
- **Not the cure as it stands:** the guard's own figure (base + admitted) was too HIGH at 15:32 (11.75 against about 10.4 by the scan: 8.11 left + 1.21 freed + 1.12 born during it).
- **Next:** `store-truth.txt` (five full counts, every 15 minutes), then a red test with writes AND deletions between two scans.

## The hub's own unit cache against the fleet's (29 December, 15:47)
- 3,484 entries, 5.75 GiB; 0.03 GiB of it also in the fleet's index. Rule: at most 6,000 live entries and 7 days unused; NO bound in bytes, nothing about the free disk.
- A read rewrites the entry (file time = last use, checked on 1,961 entries). Last use at all: 12:46.
- Unused for 3 h: 5.72 GiB, 6 h: 4.85, 15.8 h: 2.19, 24 h: 1.62, 48 h: 1.61.
- Unused for 8 h 4.55 GiB, for 12 h 3.34. Cost of a stricter age, replayed over today's 4,866 hits: 12 h → 12 hits, 123 s; 6 h → 345 hits, 7,716 s; 3 h → 1,089 hits, 20,946 s (compile time known for most).
- **Proposed stage A:** under squeeze (fleet bound below its declared share) 12 h instead of 7 days. Open: 2,416 of 3,484 entries are "grace" and outside the age rule.
- "Grace" explained: units no live unit consumes stay 24 h after their last use, then go (28 December 13:20–20:02: 1,304 → 214). No fault.
- **Stage A written, NOT RUN:** `hub-units-yield-stage`, 9 files, da533a2b6313. Squeeze = cap in force below `casRoleFloorBytesV1` of a serving role (60 GiB for the cache host); then both periods 12 h (`squeezedUnusedMilliseconds`). To do: red on old and green on new text, neighbours (schedule, supersession, maintenance), types.

## A held class does not hold `repo fleet run` (29 December, 16:20)
`checkoutTestPlatformV1` gets no gate class from the client of the remote operations, so `heldClassV1` never sees `cargo check`, `cargo build` or `typecheck` started through `repo fleet run`; only the mark of a machine stops them. To decide with "marks per machine AND class".
- **Stage A proven 16:41** (`yield-proof.txt`): old red, new green; main lands it after the graph on 29 December.
- **To repair:** build-script runs carry no `slot`, so `claimUnitV1` never refreshes them on a hit (245 entries). Red with old and new text: "a hit on a key refreshes its stored time (claim)" in `🪢️supersession/🧪️tests/🟦️.ts`, fails at the first lookup of its fixture.
- **Count of the store, five readings** (15:40–16:38): really 9.55/9.93/10.06/10.36/7.51, counted 8.11/8.11/9.44/8.68/6.12 GiB: 0.6–1.8 too low.
- Cause of that red: the fixture has `outputs: []`, the schema `Entry` demands `minItems: 1`; the lookup skips it as invalid. One stage tomorrow: refresh runs on a hit, repair the fixture, same test for a run.
| `draining-row-is-not-a-second-worker-stage` (30 December, 06:05) | the Rust twin of `placementRegistrationsV1` ignores `draining`, so a restarted worker counts as ambiguous beside its old process (found by worker-readiness). Rust filtered like TypeScript, one shared set of 9 cases for both. TypeScript test queued; Rust NOT compiled; takes effect only with the next native release |

## Added 30 December, about 10:45

- **After the four landing stages, read-only first:** why `repo capacity run --memory=128` on g1-m18 (process 921, wrapper of `🛡️hold-recovery.py`) holds about 720 MB and 13 % of a core for a child of about 8 MB, and which other long-lived processes on the workers go through the same wrapper. Only this one: a line in the ticket. Many: a small stage. The guard itself stays; the user decides about it.
  - **Looked at, 30 December 12:43:** only this one; no stage. See `report-2026-12-30.md`, 6p.
- **`mcp-light-front-r2-stage`:** switched off by default (`SEMIO_MCP_LIGHT_FRONT=on` turns it on). The switch is temporary: after a good trial it goes and the light front is the only way; after a bad one the stage goes. **Date of removal: 6 January 2027** (agreed with the main session): by then the switch goes, or the stage goes. It lands alone, when the official run is green, the types are checked, and either the user has said no to switching the server "semio" off, or the main session says so. No further work on it until then. State 30 December, 11:30, run by remote-cache-exec on the repaired text: publication 56 passed, exchange 10, revalidate 18, observe 29, the front's own file 38; none failed (exit codes not recorded in that pass). Byte comparison with the switch off: standard output and exit status identical, 1,821 bytes. Official run taken out of the queue at 11:31 on the main session's word; it goes in again when the main session writes.
- **For the next native release:** the whole list with its files stands in `native-release-list.md`.
- **Open question, no work now:** the memory guard on g1-m18 read "danger" at 10:51 with about 3.5 GB available, although its published limit (`dangerMegabytes`) is 819 MB. Which other sign raises the level (pressure, swap, a tool of 3.8 GB)?

## Ended stages of this ticket (30 December 2026)

Set aside on the word of the main session; nothing deleted, none of them may be landed: all stand on an older `👷️worker/🟦️.ts`.

- `unit-timeline-stage` and its test copy `unit-timeline-test-stage`
- `cargo-need-stage`
- the test copies `rce-check-stage` and `rce-check-first-replaced`

Whoever takes up the idea of the first two starts again from live.

## A full store ends a carried job at once, and it says so (word of the coordinating session, 31 December, 13:50)

- **Seen:** g1-m10, 31 December. Cargo ended at about 13:38:55; the hub showed "preparing" until my limit cancelled the job at 13:44. The hub had 23 GiB free, below the 27.8 GiB its store needs to take an upload.
- **Read in the code, not yet reproduced:** `retryRemoteExecutionContentOutageV1` (`🗄️content/🟦️.ts`) treats 507 like an outage and asks again until `worker.outage.seconds` is over, without a word. `putRemoteArtifactsV1` (`📦️artifacts/🟦️.ts`), which sends `cargo.log` and the `.wasm` files, uses that policy as it stands. Compile units already have `retryStoreFull:false`; carried jobs, tests and linked programs do not.
- **To do:** `putRemoteArtifactsV1` with `retryStoreFull:false`. The verdict of the job (exit code, tail) goes back in the answer in any case; the missing log becomes a named fault: the store is full, how much is free, how much it needs, en and de. While an upload waits for a real outage, the progress line says so instead of "preparing".
- **Tests:** a store that answers 507 on every write: the job ends within a second or two with exit code and tail kept and the reason named; a store that is away for a moment: still waited for; the same for a log and a `.wasm` file.
- **To look at with it:** the same line in `👷️worker/🟦️.ts` (618) for tests and linked programs.
- Place: behind the critical path, before large carried jobs run in numbers.

## Room for lanes that already lie there, in the maintenance pass (`the-worker-lets-lane-images-go-by-itself-stage`)

- lean-builds writes two parts: a carried job takes its own lane with it at the end, and a function that removes what is already lying there (images and plain folders). It sends the line to call.
- The stage today calls only `retireIdleLaneImagesV1`. The second function goes beside it, behind the same conditions: only while nothing of others and nothing of the machine's own runs or waits, one pass at a time, with an end in sight and a line in the log per lane.
- Named lanes (`lowpoly-current` on g1-m21) and claimed, live, held or reserved ones stay. To be checked in the function before it is called, not assumed.
- Order: lean-builds' function live first; then this stage gets a new base and a test with one idle, one named and one live lane.
- **Function for machines with lane images** (lean-builds, `an-idle-lane-lets-its-image-go-stage`, cb63180b…, its tests have not run): `letIdleLaneImagesGoV1(root, ports, nowMs, {attached, needed, from})` in `🏊️pool/🧩️image/🟦️.ts`; ports from `laneImageReclaimPortsV1(root, signal)`, `from` is `LANE_IMAGES_GO_FROM_ATTACHED_V1` (24). Read by me: it judges every lane anew under its own claim; claimed, live, held, restart-held, reserved and named lanes stay; below 24 attached images it does nothing. So the call needs no check of its own, only the number of attached images and of those the next job needs.
- Call site: `🛰️sidecar/👷️agent/🍃️lane-images/🟦️.ts`, after `retireIdleLaneImagesV1`.
- **Function for plain folders and images alike** (lean-builds, 14:03, `a-carried-job-takes-its-lane-with-it-stage`, a25831b3… since 14:07, tests and types not run): `trimWorkerLanesV1(checkout, signal, {dryRun})` in `🏊️pool/🧹️idle-trim/🟦️.ts`. Trims idle lanes to the limits of the policy (16 lanes, 4 per workspace, bytes); claimed, live, held, retained, named lanes and those used within 12 hours stay. A lane whose job is over carries a mark if it could not go at once; the maintenance takes it whatever the limits and the 12 hours. After a failed Cargo, a `check` or a `test` the lane goes before the log is handed in, so a hanging hand-in no longer leaves it; after a wasm build it goes after the hand-in (that case has no test of its own). Lanes from before have no mark. All this by lean-builds' word, not read by me yet.
- **The line** in `🛰️sidecar/👷️agent/🟦️.ts`, instead of the `retireLanes` entry: first `trimWorkerLanesV1(context.root,signal)`, then `letLaneImagesGoV1(context.root,signal)` from `./🍃️lane-images/🟦️.ts`. Only when lean-builds' stage is live, and with a dry run on every machine first, by the coordinating session's word.
- **Shared file** `🛰️remote-operation/👷️worker/🟦️.ts`: my `a-carried-source-is-its-own-root-stage` goes first, unless lean-builds' stage is ready earlier; then mine takes the new base. `a-carried-test-tells-its-whole-result` comes after both.

## A carried source sends no private key (asked for by change-sets, by order of the coordinating session, 14:12)

- Stage `a-carried-source-sends-no-private-key-stage`, 986be7e5…, 6 files, after change-sets' `m03-tool-private-key-capture-stage` (it calls that judgement and writes none of its own). Files parse, imports resolve, the Python model runs; tests and types have not run.
- Place: the common sending step (`📤️send`), judged on the same bytes that are hashed, before anything reaches the store. So the gate's laid folders are covered too.
- "Tracked" means here: git holds exactly this CONTENT at this path of the checkout the command runs in (index id compared). An equal path with another content, or no checkout, counts as not tracked.
- Hashes kept from earlier calls are version 2 now, so no file passes unjudged because it was hashed before. A source that was sent before the landing and is only named by its digest is not judged again while the store still holds it.
- Check: `no-private-key-on-its-module-CHECK-ONLY-stage` (only the `🔑️private-key` folder of change-sets, whose stage gets a new sum; key test and the carried-source test), red side `a-carried-source-sends-no-private-key-red-CHECK-ONLY-stage`, both queued.
- Shares `🔌️client/🟦️.ts` with `any-machine-reads-files-of-any-other`: check the base before the landing.

## A carried component is described on the worker (asked for by play-on-the-fleet, 14:20; about 78 components)

- In one job: build the component for wasm32-wasip2, build `semio-plugin-describe` for the worker from the same source, run it confined on the `.wasm`, return only the named descriptor files with their digests. No native program goes to the hub.
- Waits for: the critical path, lean-builds' lane stage, and play's answer (exact call, files read and written, sizes, whether transpile and `wasm-opt` belong to it).
- Before all 78 are planned: does the second real component get its common crates from the shared cache?

## g1-m08's own text of the agent role (secured by fast-landings, 31 December)

**14:36: `change-sets` makes this stage, I read it.**

- Source: `~/.local/share/semio/m08-own-sidecar-agent-2026-12-31.ts`, written there on 28 December, never sent. Compared with live by reading only.
- Worth taking: `runAgent` stops its children, the relay, the timers and the address watch in a `finally`; it reacts to a drain also while it looks for the scheduler and before a worker starts.
- Not to take: its drain timer (live has one, with both languages) and the older imports; it lacks live's holds after a refused cache.
- `startupDigest` as a parameter needs the caller in `🛰️sidecar/🟦️.ts` too.

## A carried job says what the cache did (word of the coordinating session, 14:40; written 14:51)

- Stage `a-carried-job-says-what-the-cache-did-stage`, f2a4623f…, 6 files, after lean-builds' `a-carried-job-takes-its-lane-with-it-stage` (same worker file, their text is its base).
- It reads the rows the unit cache writes per compiler call of the job's own lane, from the job's start on: "unit cache: 0 crates restored, 2 compiled, 2 kept / …", with the reasons why something was not kept or not offered to other machines. With no row for any crate: "unit cache: OFF. It answered for none of the N crates …".
- The line stands in `cargo.log`, in the error stream and in the tail of the answer; when the cache was off also in the output tail.
- Not run: tests, types. Check stage: `cache-line-on-the-lane-CHECK-ONLY-stage`. No test yet of the worker's `finish` with it; the first real job shows it.

## The same sandbox for carried jobs (word of the coordinating session, 14:40)

- Today `checkoutRun` starts carried jobs directly, not through `sandbox.wrap` (`👷️worker/🟦️.ts`). Files and network stand open.
- To write as a stage of its own, behind the openings: the fence of `a-stage-test-on-a-worker-is-fenced` widened to `operation` runs of Cargo: writable the job's folder, its lane, the unit store, the capacity ledger; the network only to the hub's cache and scheduler. First find out what a carried build really touches.

## Why an open machine gets few units (measured 31 December, 15:13:10 to 15:18)

- g1-m10 is open and idle since 15:13:06. The only machine that builds Rust in that time is g1-m02.
- g1-m02 compiled 135 units itself and gave 8 away. 126 stayed with the reason `local-slot` ("a local place is free"), 1 for incomplete inputs, 1 fell back. (`why-not-lent.ts`; window ends a little after the reading.)
- Corrected 15:22: most likely the rule for small units, on purpose (`🚀️offload/⏳️unit-wait/🔣️.json`, `small.belowMilliseconds` 2000): a unit under 2 s stays at home, because the way alone costs about 6 s (measured 27 to 30 December). That path answers `local-slot` without naming the state of the fleet, and all 126 came without it. The durations of the 126 were not measured. To look at: whether the way can be made shorter than 6 s.

## State at 15:54 (openings, carried jobs)

- Open: g1-m10 (15:13:06) and g1-m18 (15:23:50) without mark, three watchers each; g1-m07 lent since 15:50:50 (`lend-for-units.py`). g1-m16 waits for its own work to end, then proof and lend by itself.
- Tried on g1-m07, 15:40:56 to 15:44:56: a lend with no watcher ends by itself after its four minutes.
- g1-m10, in this order: glTF twice, lane repair (mended), check of change-sets, its release build, play's tiny source with LTO off twice, play's stdio-media, dashboard's one crate, dashboard's twelve.
- g1-m18: renderer, then nine hub apps (live-is-whole), then the six Rust stages of change-sets.
- Carried tests still run without the sandbox (`checkoutRun` starts directly). change-sets holds back the sync tests for that reason. Fence for carried jobs: first thing after the openings.
- To write: the test in `grant-record` that waits a fixed 160 ms for the `.stats` file should wait for the file.
- To find: why `stop-transfer.test.ts` line 76 is red on live; why a plain `cargo check` of a cdylib is predicted at 6,144 MB (told lean-builds).
