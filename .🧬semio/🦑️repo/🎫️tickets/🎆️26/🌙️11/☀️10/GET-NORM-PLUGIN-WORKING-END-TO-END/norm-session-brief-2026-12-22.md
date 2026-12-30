# One session per norm: shared brief

Fifteen sessions work in the same checkout at the same time, one per norm. A sixteenth, the coordinator, owns everything shared.

## Paths
- Repo: `/Users/ueli/Documents/semio`. Read its `CLAUDE.md` first; it applies.
- Ticket folder `T`: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END`. The ticket is open: never call `ticket_open`, `ticket_close` or `ticket_reopen`.
- Your norm `N`: `✏️s/🔌️plugins/📕️norm/🗿️artifacts/<emoji><norm>/`, its own Cargo workspace.
- State so far: `T/coordinator-handoff-2026-12-22.md`, `T/open-gaps-2026-12-21.md`, `T/norm-typescript-unhosted-2026-12-21.md`, `T/native-rust-norm-2026-12-21.md`.

## Who writes what
- You write only under your own `N`, plus your report and your own output files.
- Shared code belongs to the coordinator: the framework, the main norm workspace (`⚖️compliance`, `🎬️structural-scene`, `📇️registry`, `🧮️mechanics`, ...), `✏️s/🔌️plugins/📕️norm/🧪️tests`, `🔮️oracles`, Hub, Play and repo tooling. Small additions that only concern your norm (its rows in the oracle catalogue, its route case) are yours; re-read the file right before editing and touch only your rows.
- A fault in shared code that blocks you: write it under "Shared faults" in your report with the exact error, file and proposed fix, then continue with other work. The coordinator reads those.
- No git command that modifies the tree, no worktrees, no branches, no commits.

## Done means
1. `check --all-targets` passes for your workspace, then its Rust tests pass.
2. Its TypeScript tests pass, and its cases in wire-twins, mutation-aggregate, schema-sync and catalogue pass.
3. `repo schema twins check --under "<N>" --explain` shows no drift.
4. The open items for your norm are closed or reported with the exact error.
5. The README of your norm claims nothing that does not hold.
6. The hosted browser route is NOT yours to run: the coordinator runs one acceptance for all 15 once the graph worker is fixed.

Never weaken a test, pin or fixture just to turn it green. Decide which side is right from the schema and the standard. A fixture whose decoded value would change is fixed by hand and named in the report. No normative value may be marked verified without a source.

## Machine: 16 GB, shared by all sessions
- Cargo only through `repo cargo --store=shared --configuration=prototype --language=en -- <check|test> ... -p <crate>`, run from `N`. One cargo run at a time per session, scoped with `-p` batches. The capacity queue admits them; waiting is normal, so work on something else meanwhile and never cancel a queued run for being slow.
- `repo test-file <paths>` for TypeScript. If it stays starved, run the entry file directly: `/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun test ./<entry file>`.
- At most two subagents at once per session. Subagents never close the ticket.
- Before starting a command again, check whether its output is still changing.
- Do not run `repo cache gc`, not even as a dry run: it reserves over 2 GB ahead of every build. The coordinator watches the disk.
- `🧪️tests/🧬️mutation-aggregate/🟦️.ts` under plain `bun test` runs 0 tests and exits 0 until it is fixed. A pass counts only with the number of laws that ran; `T/en1991-aggregate-laws.ts <law prefix>` runs them directly.
- Never kill a process you did not start unless its exact command proves it is stale.
- The installed `repo` binary may still have the old twin renderer until the coordinator reinstalls it. Do not "fix" committed twins to match it.
- If the fleet fails, run natively.

## Output
- Report: `T/norm-<norm>-2026-12-22.md`, updated as results land: a table of check, tests, twins with run ids; fixes with paths; open items; shared faults.
- Raw output: `T/🗑️generated/<norm>-*`. Delete only your own files when finished.

- The coordinator ended the `semio` MCP server of each norm session: sixteen copies reserved 11 GB and locked out every build. Norm work does not need it; do not reconnect it.
- A log line "lane … waits (host-free)" is normal queueing: four compiler lanes exist and are reused as builds finish, and memory allows only about two builds at once. Leave the cargo run queued, do not restart it, do not free disk, and do reading, TypeScript or README work meanwhile.
- Never wrap `repo cargo` or `repo test-file` in `repo capacity run`: they book their own memory, and a wrapped run holds memory while it waits for a lane, which can stall every build. Only direct bun and python runs are wrapped.
- If a lane wait shows no change for 30 minutes and no cargo process is running anywhere, tell the coordinator.
- `repo test-file` works again (proof: 20261222T015439477Z-96696-mmle2q, 12329 pass). Restart only test-file runs that started before 02:21.
- The shared suites now run their tests under plain bun too, and schema-sync covers all 15 norms. It is red on purpose: see `shared-suites-2026-12-22.md` for the mismatches of your norm. Ignore the category `missing-accepted` in TypeScript readers (generator fix, coordinator).
- The Rust mutation test host of most norms calls `.expect(...)` on a closure; the table in `shared-suites-2026-12-22.md` names your file and line. Fix it in your folder before you run the Rust tests.
- Never run `sync.py --apply` without `--artifact <norm>`.
- Do not start a whole-norm `repo typecheck` before the coordinator reports the new `repo` as installed: it asks for 4096 MB and blocks everyone behind it in the memory queue. Check only your changed files.
- Until the coordinator reports the new `repo` as installed: start no new Rust check and no test run over 1 GB. Checks that are already compiling go on.
- 22 Dec, about 04:30: the coordinator ended all Rust checks that were only waiting (exit 130), so that the new `repo` can be built. Do NOT restart yours. You get a message when the new `repo` is installed, a few norms at a time. Work already compiled stays in the cache. EN 1994 and EN 1991 go on.

## No links into the live tree

Scratch copies never contain links (`ln -s`) into `/Users/ueli/Documents/semio`; use real copies (`cp -c -R`). Deleting or restoring through such a link changes the live files: a linked snapshot lane deleted `🌎️hub` twice. Remove an existing link with `unlink <link>`, never with `rm -rf`. If a check is refused because the lock file is stale, run `python3 lock-add-dependency.py <package> <dependency>` from the repository root.

## Rust runs with the new `repo` (installed 05:31, corrected 06:02)

- Start only when the coordinator calls you: few runs at a time, each of them wide.
- Test the lock first (compiles nothing): `repo cargo --store=shared --configuration=prototype -- metadata --offline --locked --format-version 1 --manifest-path <dir>/Cargo.toml`.
- Then `repo cargo --store=shared --configuration=prototype --parallelism=16 --language=en -- <command>`. Always pass `--parallelism`; without it a run asks for up to 10 GB and blocks the queue.
- Why 16: packages compile on the other fleet Macs. Here a job mostly waits on the network and costs 112 MB; a run starts at about 4 GB because it reserves room for one large local compile. The earlier advice (2 jobs, about 1.2 GB) was wrong: 2 jobs still start at 3.3 GB and are much slower.
- "could not compile" without an `error[...]` after waiting for memory is not a code error; run again. Never wrap `repo cargo` or `repo test-file` in `repo capacity run`.

## Cargo mode, state 08:20 (replaces older numbers above)

- Offloading works again since 06:45 (the fleet store had been full from 00:04 to 06:45, everything compiled here without a message).
- **Check** (`check`, `clippy`): offloaded, `--parallelism=16`, no `SEMIO_OFFLOAD`. It needs up to 3,968 MB to start, so only ONE runs at a time and the coordinator calls it.
- **Tests** (`test`): `SEMIO_OFFLOAD=never` and `--parallelism=4`, start at about 1.7 GB; the compiled units of the check are reused.
- If an offloaded start has waited more than 5 minutes, end it (SIGINT) and take the local start.
