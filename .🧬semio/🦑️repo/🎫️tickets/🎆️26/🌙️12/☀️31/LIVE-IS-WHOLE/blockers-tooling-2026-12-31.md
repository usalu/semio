# 🧰️ Ten tooling blockers: proposed decisions, 31 December 2026

Read only, on the hub. Nothing was run, built or tested; no blocker was triaged or resolved; no other machine's logs or `.cache` were read (the run ids in the evidence were not opened). "Read" means seen in the live source. "Inferred" is marked.

Paths: `F` = `🧰️framework`, `R` = `F/🛍️products/🦑️repo/🔨️modules`, `L` = `R/📚️library`, `P` = `F/🔨️modules/🏃️process`.

None of the ten is proved gone on live, so none is proposed as `resolved`.

## Summary

| Id | Decision | Priority | Owner |
|---|---|---|---|
| g1-m18-1342 | accepted | p1 | `worker-readiness` (the executor half: `remote-exec`) |
| g1-m21-777 | accepted | p1 | `live-is-whole` |
| g1-m21-780 | duplicate of g1-m21-777 | | |
| g1-m21-779 | duplicate of g1-m21-777 | | |
| g1-m21-776 | duplicate of g1-m21-777 | | |
| g1-m21-778 | accepted | p2 | `live-is-whole` |
| g1-m10-1101 | duplicate of g1-m21-778 | | |
| g1-m15-689 | accepted | p2 | `fast-landings` |
| g1-m15-690 | accepted | p3 | `fast-landings` |
| g1-m18-1336 | accepted | p2 | `lean-builds` |

## g1-m18-1342: stage `dependencies` fails on "was written 9 minutes ago"

**Cause (read).**
- The message is raised by `P/🔒️leases/🚚️moves/🟦️.ts:43` (`stayV1`, key `content-stays-written`; text in `📖️texts/🔣️.json`). The holder is a write younger than the quiet time of 10 minutes.
- The caller is `imagelessMountSettledV1`, `P/🏗️build/🏠️machine-state/🟦️.ts:70-80`: a partition without an image has content in its bare mount folder `m`; before moving it aside the move is guarded, and a "stays" answer is thrown with code `partition-in-use` (line 75). `requireMachineImageMountedBelowV1` (line 86 onwards) reaches it for every path asked below `m`.
- The readiness loop knows no "wait" for this. It records an ordinary failure with back-off and reports a blocker: `L/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts:1443-1472`. Only exit 75 (`Policy.retryExit`) keeps the back-off short, and this refusal ends with exit 1 (from the report; the place where the command turns the error into 1 was not traced).
- Why something was writing: the ticket note `☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/fleet-heals-itself-2026-12-30.md` ("Two more gaps") records that remote compile work wrote blobs into the plain folder `.cache/b/d/m` of the unmounted partition. A search of `L/🏗️build/🌐️remote-execution` found no check of the mount before writing. What took the image away is open.

**Should the caller wait instead of failing?** Yes. The refusal is temporary and names its own delay. Waiting alone is not enough: while the machine still takes remote work the folder never gets quiet.

**Existing mends.** No stage under `~/.local/share/semio` whose name matches `partition|dependenc|ready` was found to make this wait. `dependencies-frees-itself-stage` is about disk space and is not on live (14 files at base, 1 changed since). `rust-partition-birth-stage` is not on live and concerns the rust partition. The same note says g1-m18 got its partition back at 00:40 by a later command once nobody had written for ten minutes (their reading, not checked). So the machine recovered; the fault in the code remains.

**Mend.**
1. `🚦️ready/🟦️.ts` and its schema: a stage whose cause is `partition-in-use` with a recent write becomes a wait (own code, next attempt after `again` minutes, not counted as a failed attempt, no blocker report unless it lasts over a declared time), and remote work is closed on the machine while it waits.
2. The executor of remote work (`L/🏗️build/🌐️remote-execution/👷️worker/🟦️.ts` and the sidecar cache) refuses with a reason while partition `d` is not mounted, instead of writing below the bare folder.
3. Test: a vector under `🚦️ready/🧪️tests` (stage refused with `content-stays-written`, then free: one wait, then success, attempts unchanged) and one under `P/🏗️build/🏠️machine-state/🧪️tests` (write into a bare mount while unmounted is refused).

## g1-m21-777, with 776, 779, 780: MCP calls stay pending without progress

**One cause (inferred from the texts).** All four are from g1-m21 between about 18:24 and 19:42 CET on 30 December, all name `repo test-file`, `typecheck` or `exec` calls that give nothing for over a minute. 776 says the same call through `bun test` finished. 777 is kept as the main one because it carries evidence.

**What an MCP call reports while it waits (read).**
- `R/🔌️mcp/🏃️process/🦀️.rs:145-146`: only stderr lines that begin with `[script] ` become progress messages. The capacity gate writes `[capacity] waiting {seconds}s for {operation}: {reason} ...` (`P/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json`). Those lines go into the stderr capture and reach the caller only with the final result.
- Line 172: with no `[script]` line the call reports the single word `running` every 10 s.
- `R/🔌️mcp/🔨️build-runner/🦀️.rs:78`: the wait for one of the 8 slots of the server is said once, with no further message.
- `🔨️build-runner/🦀️.rs:156` runs the child with no time limit.
- `R/🔌️mcp/🔐️session/🦀️.rs:86`: without a `progressToken` nothing is reported at all.

So a call that queues for memory looks exactly like a hung one. Not checked: whether these calls really queued (g1-m21's logs were not read), whether the client sent a token, and whether that client shows progress to the agent.

**Mend.** `🏃️process/🦀️.rs`: `[capacity]` lines become progress messages too, and the heartbeat says the elapsed seconds and the last line seen. `🔨️build-runner/🦀️.rs`: repeat the slot wait with its time. A call that only queued should also say so in its result (seconds waited, for what). Test: a language-neutral vector in `R/🔌️mcp/🧪️tests/🏗️build-surface` (child stderr lines in, progress messages out, English and German). This changes the native `repo` binary, so publishing it needs the user's yes. Existing owner ticket: none found for this cause.

## g1-m21-778, with g1-m10-1101: `repo format` finds no Prettier

**Cause (read).**
- `repo format` runs `repo tools exec prettier` (`L/🎛️commands/🧹️code-style/🦀️.rs:170`).
- The tool is registered in `P/🧰️tools/🔣️.json:1909` onwards: version pin `package.json` `/devDependencies/prettier`, provisioned by `repo tools setup all` through the dependency install, located as the package script `prettier/bin/prettier.cjs` in `node_modules`.
- The root `package.json` has **no `prettier` entry**, neither on live nor in `HEAD`. `bun.lock` names it only as an optional peer of another package, and `node_modules/prettier` does not exist on the hub. No setup step can therefore install it, on any machine.

**Mend.** Add the pinned `prettier` to `devDependencies` of the root `package.json` and renew `bun.lock` through `repo dependencies lock`. Test: the registry check `toolRegistryProblemsV1` (`L/⚖️laws/🧰️direct-tool-spawn/🟦️.ts:76` onwards) must be green; by reading, it should report "the pin file gives no version" today (not run). A change of `bun.lock` makes every machine install again, so land it when disks allow. Owner ticket in 26/12/17 to 26/12/31: none found.

## g1-m15-689: `repo land` does not know a patch stage

**Cause (read).** `land` and `land check` read only `stage.json`: `L/🏗️build/🚉️land/🟦️.ts:149-151` refuses with `stage.missing` ("No staged changeset"). A patch stage has `patch-stage.json`, read by `readPatchStageV1` (`🚉️land/🎭️stage-run/🩹️patch/🟦️.ts:34`), which already returns an ordinary land changeset but is used only by the stage runs (`🎭️stage-run/🟦️.ts:285`). Still so on live.

**Mend.** `🚉️land/🟦️.ts` / `🧭️flow/🟦️.ts`: `check` (also `--dry-run`) and apply take the changeset from `readPatchStageV1` when the folder holds `patch-stage.json`, with its pinned inputs verified. Test in `🚉️land/🧪️tests`: the patch-stage fixture of `🩹️patch/🧪️tests` goes through `land check`. Owner ticket: `☀️27/FAST-LANDINGS-AND-TESTS`; the reporting ticket is `26/09/06/ENERGY-PLUGIN-END-TO-END`.

## g1-m15-690: a land dry run did not react to cancel

**What the code does (read).**
- After "Checking 9 staged base(s)" (`🚉️land/🧭️flow/🟦️.ts:115`) the live files are read and merged by synchronous calls: `landReadLiveBytesV1`, `liveHash`, `landBaseProblemsV1` in `🚉️land/🟦️.ts:134-146` and `:298`. They ask no cancel signal and report no per-file progress.
- `landCancelV1` (`🚉️land/✂️child/🟦️.ts:22-33`) takes over SIGINT and SIGTERM and ends the process by a timer. A blocked event loop runs neither, so SIGTERM no longer ends the run.

**What the code cannot explain.** The process was in state `U` (waiting inside the kernel). No handler or signal ends that; the stalled file access itself was a matter of that machine (inferred; which call hung is not known).

**Mend.** Read the bases asynchronously, one file at a time with progress naming the file, the signal asked between files and a time limit per file that refuses naming the path. Test: a port that never answers for one path; the run must end on cancel and name it. p3, because it was seen once. Owner ticket: `FAST-LANDINGS-AND-TESTS`.

## g1-m18-1336: the sealed project graph lacks its rust partition

**Cause (read).** A graph read asks for the image receipt of its own partition and of every `essential` one: `L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🔒️custody/budget.rs:108-110` and `:129-144`. `rust` is essential (`📦️budget/🔣️policy.json:20-22`), so a host without `.cache/b/r/image.json` is refused with `store-ImageMissing:rust`, although `☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/can-the-graph-publish-2026-12-30.md` finds that publishing needs no image of `r`. The hub's `.cache/b/r` has no `image.json` either. That g1-m18 failed by exactly this line is inferred from the wording; its logs were not read.

The same wording has older reports (g1-m11-854, g1-m11-890, g1-m15-547, g1-m07-820/821, g1-m16-898 in `blockers-audit.md`). The report's suggestion (put all partition images into sealed generations) does not fit: an image is per machine.

**Mend.** The graph read asks only for what it opens (`graph`, `leases`): change `needs_image` and the Rust test at `budget.rs:166`, which demands `rust` today on purpose, and check that the budget accepts the capacities without `rust` (not checked). The other half is the rust partition birth (`rust-partition-birth-stage`, not on live), which writes the receipt. Native change, so publishing needs the user's yes. Owner ticket: `FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS`.

## Not checked

- No test, build or command of the product was run; every "cause" is from reading.
- Older tickets were searched by text in `26/12/21` and `26/12/26` to `26/12/31`, not read in full.
- Line numbers are those of live at the time of reading; others edit this tree.
