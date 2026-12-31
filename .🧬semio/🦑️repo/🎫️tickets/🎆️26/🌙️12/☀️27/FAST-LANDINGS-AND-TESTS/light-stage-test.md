**First of all, for everybody (rule of the main session, 31 December): `python3 -I …/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/stage-reach.py <stage name>`, before types, tests or would-promote are spent.** It takes seconds and wants the folder's name, not its path. `STOP … native` means that the stage changes a file which a native program embeds: put the new values and texts into a file of their own that only TypeScript reads. In the night to 31 December four stages had spent types and test runs before this showed.

# 🏅️ Testing a stage without the slot (since 30 December 2026, 19:27)

For TypeScript tests of a stage. Rust tests, builds and large type checks stay in the hub's slot.

## The call, from the checkout root

`sh parallel-stage-test.sh <stage name> <test file>...` in `☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS`. The name, not the path.

- `BOUNDED_MEMORY=<MB>`: booking of one group, default 512 since 31 December, 04:52. Leave it out unless a group is known to need more: of 229 groups the median peaked at 97 MB, 90 % below 332, two above 512. A group that needs more is ended by its guard and runs once more with 1,024. A larger booking only makes the run wait for memory while it holds its turn.
- Runs that survive the end of a chat: `python3 -I light-keeper.py add <stage> <test file>...` (this folder), then `status`. Same turns, same order file.
- The check for links keeps what each file names beside the copy (`turn-<n>.facts`), by the file's number, size and both times: same lists as before (compared, 7,954 files), 33 s instead of 65 to 71 s when kept rows fit.
- `PARALLEL=<n>`: groups at once, default 3; a group is up to 14 files (`GROUP`).
- `MIRROR_WHOLE=1` does nothing any more: a clone of a whole folder blocks every other write of the volume and very probably ended the sync of the hub twice on 30 December (20:19, 20:23). Only the files the tests need are laid, one by one, one copy at a time on the machine, while the sync breathes (`gentle-copy.py`).
- More than 20 files: `sh light-in-portions.sh <stage name> <file list> <log>` (this folder). It gives the turn back after every 20 files.

Turns: two at once; four when the sync has run for 30 minutes without a restart, no beat of its last two minutes was older than 3 seconds, a sixth of the processors is idle, more than 8 GB are available and the memory guard is calm. Nothing starts while the sync is younger than 15 minutes, its last beat is older than 5 seconds, or a file `quiet` lies in `light-turns`. The stages in `light-turns/order` go first (only on the word of the main session), then whoever has waited 25 minutes, then the fewest files. Every run has the lowest priority for processor and disk.

## Never write into a copy by hand

Unchanged folders in a copy are links into the live folder, so a hand-made `cp` or `mkdir -p` into a copy can write to live and reach every machine (it happened from 20:22 to 21:03 on 30 December, without harm). Put files into the stage's `tree/` and start the script again, or run the command under `no-write-to-live.sh`, where the kernel refuses such a write.

To try a file by hand, `no-write-to-live.sh python3 -I hand-mirror.py <stage name> <new folder>` (ticket FIT-EVERY-BUILD-STEP…) lays a tiny copy in which every folder on the way to a file of the stage is real. All other folders in it are still links into live, and what a program started there writes goes to live. It gives no OFFICIAL line.

## The last line

`OFFICIAL yes` counts as the official run of these files. `OFFICIAL yes, landing: STOP native 2` counts as a test too, but the landing goes to the main session as before.

`OFFICIAL no` names its reason:
1. A program reached live's text of a file the stage changes (the kernel ends it, exit 137), or a file the tests name is live's.
2. Not every file ran, a file has no passed case, or one failed.
3. Live changed during the run in a file the tests load, or beside a test. Other changes on live do not count.
4. The reach is not known, or the stage has Rust inputs.

For a stage with a landing STOP the kernel also ends every program that writes to the home folder or the store.

## Tests that cannot go this way

A test whose program sets a macOS sandbox of its own ("commands run only on a confining sandbox"). Tried: inside a lock like ours a second sandbox is refused (`sandbox_apply: Operation not permitted`, exit 71). The script names such files with `[slot]`; run them in the hub's slot. Found by remote-cache-exec: three files of room-is-judged.

Two of them cannot run in the slot either: buildscript `☁️offload` and `☁️stage-remote`. Inside `repo stage test` the sandbox probe of the worker ends with exit 71 after 205 ms (`sandbox_apply: Operation not permitted`), so that step sets a sandbox of its own (remote-cache-exec, 30 December, 23:4x). `☁️offload` is red in the same 4 of 10 cases on live's text. They need a place without any sandbox around them; until there is one, name them as not judged in the handover.

A test that searches the whole workspace for project files, because the search does not follow links and a copy consists mostly of links: it finds only a part of them. Known (lean-builds, 30 December, 22:01): `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧪️tests/🟦️.ts`, case "the declared owners cover the generated mounts of the workspace graph and gate every Rust-compiling MCP target": red in turn-1 with one wrong owner, green on live. The other 68 cases of the file are fine. The same holds for every test that calls `generatedModuleOwnersV1` or `missingMountedModulesV1` on the real workspace. The script does not recognise these files by itself: name the red case in the handover, with its green run on live.

## What the line does not say

- That the new tests are RED on live. Show it: `python3 -I tests-only.py <stage>` (this folder) lays `<stage>-red-CHECK-ONLY-stage`; run the same script on it. Expected: OFFICIAL no, by the failures you name.
- Types, and would-promote.
- A file outside the copy that the stage does not change and that a test reads by a path put together from variables is live's; that is not reported.

## Figures (same stage, one tiny test, load 70 to 80, 30 December)

| Way | Whole | System time | Result |
|---|---|---|---|
| light mirror, without waiting for a turn | 82 s | 8 s | passed |

The 82 s and 8 s are a stage with three copied files. An ordinary stage needs 5,400 to 9,000; its cost with the new copier is not measured yet. Clearing a full copy with ✏️s took 942 s and 118 s of system time, so copies are only moved aside and cleared at a calm hour (`copies-cleaner.py`).

| Way | Whole | System time | Result |
|---|---|---|---|
| `repo stage test` today | 1,073 s | 94 s | passed |
| `repo stage test` with a cloned copy (not landed) | 305 s | 59 s | test did not start, fault of the set-up |

About 60 of the 82 s are not the test: `repo capacity run` takes a fingerprint of all inputs before every booked command, to join equal runs. An empty command took 120 s from the checkout (84 of them the fingerprint) and 35 s from a small copy.

## Imports by package name before 19:55 on 30 December

Until `own-packages.py` came in (about 19:50 to 19:55), an import like `@semio-tech/process/x` loaded LIVE's module in every copy. Read, not measured: this did not let a stage pass on live's text of a file it changes, because the kernel refuses that text since before the OFFICIAL line existed; an import that is refused fails the test. What it did mean: tests went red without a fault of the stage (three files of `mcp-light-front-r2`), and unchanged modules came from live, with the same text. So no OFFICIAL yes of today has to be taken back for this reason. Not covered by that argument: a test that swallowed the refusal before 19:39, when the kernel began to end such programs; an OFFICIAL yes between 19:33 and 19:39 is to be repeated.

## Scratch of tests before 20:50 on 30 December

Until about 20:50 on 30 December `.cache` in every light copy was a link into live, so the tests of light runs laid their private scratch (temporary files, private capacity ledger) below live's `.cache/scratch`. No source file of live was touched by it. Since then own-leases.py gives each copy a `.cache/scratch` of its own. Left at 20:54: 170 folders, about 12 MB, all of ended processes; at least 8 come from light copies, the others cannot be told apart from ordinary tests. `repo cache gc` sweeps them; nothing was deleted by hand. (Counted by lean-builds.)

## Pausing

"Pause" means ended, or the program looks for a mark file between its steps. A program stopped by a signal runs again after a short time on this hub (change-sets, seen twice on 30 December; probably the memory guard resumes it).

# 💡️ Proposal: `repo stage test` works like the mirror

A stage of its own, without haste. Not begun.

1. **Copy only what the tests need.** The import closure of the named tests with the stage's text as real files, everything else linked. `repo stage test` chooses this way when all named files are TypeScript and none is marked as needing the whole tree; `cargo`, `typecheck` and marked files keep the overlay.
2. **The kernel as witness** (macOS sandbox): no write to live, the store and the home folder; reading live's text of a changed file ends the program. Where the system has no such lock (Linux, Windows) the result says so; the way there has to be designed, a copy without links to live is the simple form.
3. **The verdict names its ground**: files run, cases, changed on live meanwhile, landing class. The reasons above become rows of the result schema, English and German.
4. **Turns and booking by the gate**: one booking per run at the learned peak, no separate lock; the order by size belongs to the gate, so it needs its writer.
5. **No fingerprint for a private run**: `capacity run` skips it when the caller says that nobody may join. This gain is independent and could come first.
6. **Law**: the same stage through both ways gives the same rows, on invented checkouts; plus today's trials: a swallowed refusal, a computed import, a file that moves during the run.

Open: tests that start `repo` itself, tests that need services, and how a test is marked as needing the whole tree.
