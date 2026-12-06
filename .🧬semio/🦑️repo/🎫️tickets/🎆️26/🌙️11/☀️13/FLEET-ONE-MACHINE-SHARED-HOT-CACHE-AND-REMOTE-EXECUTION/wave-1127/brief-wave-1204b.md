# 🧭 Wave 13 Brief (12/04 23:15)

Goal: remove the top blockers named in `W/worker-feedback-wave-13.md` with **clean long-term solutions only**. That means no workarounds, no compat layers, no flags that keep the old path, and no "for now" fallbacks.

Read first:
- `W/worker-feedback-wave-13.md`: your theme row.
- `W/brief-wave-1203.md` and its addenda, which bring in `W/brief-wave-1201.md`, `W/brief-lane-rules.md` and `W/brief-wave-8-common.md`.
- `W/brief-restage-1204.md` and its 16:30 and 21:05 addenda.

Short form of the rules:
- Work autonomously; never ask.
- No sub-agents. Every command runs in the foreground; wait with `/bin/sleep 20` loops. Detach only long runs, with `nohup … & disown` and a log under `T/🗑️generated/<LANE>/`, and wait on that log.
- Stage only; never edit live files.
- No git writes and no worktrees.
- No `pkill` or `killall`; kill only pids you recorded.
- Never fix anything with a restart, and never change worker system settings.
- `cd` explicitly in every Bash call, and use `/usr/bin/grep`.
- Do not close the ticket.
- CLAUDE.md code rules:
  - schema-first, bilingual en/de, TDD with an independent oracle;
  - emoji docstrings, and no comments inside definitions;
  - no legacy or compat code, and no deprecations.

Design before code:
- Find the real call sites. Wire what you build into them. A library that nothing calls is not done.
- The worker reports link markdown files in other tickets. Find them with `find .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12 -name '<file>'` and read the ones on your theme.
- Check what already exists before you write new code: existing contracts, protocols and schema. Extend the owning module; do not build a parallel one.
- If a queued stage already holds part of your theme, stack on its tree files and put its id in `after`. Do not duplicate it.

Proof:
- One land overlay per lane at nice 15 with `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`. Reuse it for every proof, and delete it at the end; eject any APFS mounts first.
- 3-way merge stale-base files the way the land does.
- Run the touched tests with direct bun, not `repo test-file`, which runs on a fleet replica. Add a stage-restricted typecheck.
- Rust: use the pinned nightly cargo directly with a private target dir, `CARGO_BUILD_RUSTC` set and an empty `CARGO_BUILD_RUSTC_WRAPPER`; see `W/result-RS20.md`.
- Python: set `SEMIO_TEST_PYTHON_BINARY` to the pinned 3.14.
- Load is 45–60, so run one heavy process at a time.

Deliver:
- **Stage.** Stage under `/Users/ueli/semio-wave-sp/1204/<LANE>/`. If the theme splits, split the stage into independently landable parts of 20 files or fewer each, chained with `after`.
- **Precheck.** Run `cd T/🧰️scripts/H403 && python3 ../precheck/conflicts.py queue.txt 200 ../../🗑️generated/H403/train.log`. It must print OK.
- **Queue.** Add one line per stage to `T/🧰️scripts/H403/queue.txt`. Re-read the queue and `train.log` right before the write, and write atomically.
- **Result.** Write `W/result-<LANE>.md`. Its first line is `ready to land: …` or `not ready: …`. Include the before and after measurements.
- **Coordination.** Append one line, `<LANE> HH:MM (12/04): …`, to `W/coordination.md`.
- **Report.** At most 10 lines.

## Addendum 00:40 (12/05): the overlay hub folder is a symlink to live
RS31 found that the land overlay's hub folder is a symlink into the live tree, so copying stage files into the overlay wrote into LIVE. The bytes were identical that time; with different bytes it would have been a live edit. Until lane OV1 lands its fix:
- before every copy into an overlay, check `realpath` of the destination directory: it must lie under `~/.l` or `~/.l-H403`;
- run `find <overlay> -maxdepth 4 -type l` and never write through a link that resolves outside the overlay;
- for the hub tree, replace the link inside your own overlay with an APFS clone (`cp -cR`) before you copy stage files.

## Addendum 02:25 (12/05): direct bun needs the runner's timeout and Python
FX3 found that 8 "reds" in the test-file command test were only proof-setup gaps. Direct `bun test` uses bun's 5 s default timeout and lacks `SEMIO_TEST_PYTHON_BINARY`, while the runner sets both. When proving with direct bun:
- pass `--timeout 120000`;
- export `SEMIO_TEST_PYTHON_BINARY` set to the pinned 3.14.
Only a failure that persists with both set counts as a red.

## Addendum 03:30 (12/05): never write after a cd that might fail
RR4 overwrote the live root `🟦️.ts` for 2 minutes. A `cd` failed and the next write ran in the repo root. OV1 also wrote 5 live files.
- Chain every write to its `cd` with `&&`, never `;`. Better, write to absolute destination paths only.
- Before any `cp`, `mv` or redirect into a stage or overlay, assert `realpath` of the destination dir starts with your stage root or your overlay.
- If you ever touch a live file, report it at once in your result and coordination line. Restore it only from bytes you recorded yourself before the write.

## Addendum 03:55 (12/05): pinned Python path
The `~/.local/bin/python3.14` link is dangling: it points to `interpreters/cpython-3.14-macos-aarch64-none`, which does not exist. Until lane PY1 lands its fix, set `SEMIO_TEST_PYTHON_BINARY=/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14`. Do not use `/usr/bin/python3`.

## Addendum 09:50 (12/05): never hard-link live files
GT1's overlay scripts used Python `os.link(live, overlay)`. That gave 53,928 live sources a second link, which breaks `repo cache cas` and the source revision reader. Copy live files only by APFS clone or a real copy: `cp -c`, `cp -cR`, `shutil.copyfile`, `rsync -a` without `--link-dest`. Never use `os.link`, `ln`, `cp -l`/`-al`, `pax -l` or `rsync --link-dest` on files of the live tree. Do not reuse GT1's `mkov*.py` scripts.

## Addendum 14:35 (12/05): heavy proofs take a host proof slot
Swap reached 73.8 of 74.8 GiB, and the lands' own gates could get no capacity grant, so TC1k's tests were NOT RUN. From now on, every heavy proof command (tsc, `bun test`, cargo, `repo stage chain`, an overlay build) must run through `T/🧰️scripts/proof-slot.sh <LANE> <command…>`. The script grants at most 4 host-wide slots, runs the command at nice 15, and releases the slot when the command exits. While you wait for a slot, do cheap work: merges, reading, writing. Never run two heavy commands at once.
