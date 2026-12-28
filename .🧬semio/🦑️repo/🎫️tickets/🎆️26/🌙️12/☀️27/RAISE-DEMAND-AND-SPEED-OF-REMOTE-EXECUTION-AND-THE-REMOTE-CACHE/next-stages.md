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
| `slow-answer-is-not-a-miss-stage` | being written; a lookup without an answer is not a miss, the wait follows the unit's cost; numbers in `slow-hub-costs-builds.md` |
| old type error in `🧹️cache-gc/🧪️tests/🟦️.ts`, line 551 | small repair after `cache-gc-unknown-stays-3-stage` has landed; with lean-builds' new `🪣️stage-sweep` test both files are then clean |
| `membership-private-manifest-stage` (3 files, after both membership stages) | in the queued check. Despite its name it holds only this: a package whose named workspace has not arrived enters no member list. The private manifest itself is a design: `build-on-a-lagging-machine.md` |
| focus stays local | WAITS for the next native binary: the focus never arrives today. `repo cargo` passes `focus: &[]` (`🛤️session/🦀️.rs:746`), the TypeScript build `focus: []` (`🎟️admission/🟦️.ts:1355`). First hand it on (Rust), then the rule in the unit cache: not offered to the fleet while the local admission grants the memory, else to the fleet; crate names have underscores, package names hyphens |
| six older stages (unit-timeline, cargo-need, gate-submitted, remote-lock-schema, cargo-handover, live-reds-remote) | to be rebased on `refusal-reason-stage` once it is live |

**20:50:50: `refusal-reason-stage` is live** (43 files). To do: time of the scheduler's renewal (`watch-scheduler.py`), table one hour later (`refusals-table.py`; before, 17:00 to 20:50: free 3 of 13 ran, tied 1 of 26, nobody waited in the queue), repeat of the two test files (in the membership check).
