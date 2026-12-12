# 🤝 Rules for every agent working in this ticket

Ticket folder `T=.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/PROCESS-ARTIFACT-STEP-TREE` (repo root `/Users/ueli/Documents/semio`).
Read `$T/DESIGN.md` first (the target model) and the repo's `CLAUDE.md` / nearest `AGENTS.md` files.

- The repo is one shared, live-replicated worktree. Other agents edit the same crates at the same
  time: re-read a file right before you edit it; never revert changes you did not make.
- NEVER run git commands that modify the repo or working tree (commit, stash, checkout, reset, restore, clean…).
- Build/test ONLY through `repo`, gated by capacity, e.g.
  `repo capacity run --memory=5500 -- repo cargo --store=shared --configuration=prototype -- test -p <package> --test <target>`
  (one `-p` per invocation; several `-p` flags only test the first). Process3d editor links peak near 7 GB:
  the machine has 16 GB, so never run more than one heavy cargo yourself; the capacity gate queues you.
- Launch long runs detached (`nohup … > $T/🗑️generated/<name>.log 2>&1 & disown`), never wrap them in
  `timeout`, and wait by polling the log. Kill ONLY pids you launched yourself (record `$!`); never
  `pkill -f`/`killall`.
- Put every log/script/report you make under `$T` (logs under `$T/🗑️generated/`). NEVER delete
  `$T/🗑️generated` or anything in it you did not create.
- If the disk drops below ~15 GB free (`df -h /System/Volumes/Data`), run `repo cache gc` and prune
  stale cargo build units older than 12 h while no cargo runs.
- Code style: concise; no comments inside function bodies; every docstring starts with a unique,
  fitting emoji; schema-first (JSON schema + Rust + TS twins kept in step); no legacy/compat layers,
  no migrations, no deprecations — fix every fixture/constructor by hand.
- UI text: English and German for every label (`Process3dLabels` in `✏️editor/🗣️terminology`).
- Finish with a markdown report `$T/<YOUR-AREA>-REPORT.md` (what changed, files, test commands and results)
  and reply with a short summary pointing at it.
