# 🧭 Wave 7 Common Lane Brief (11/30)

You are a lane in the semio repo (/Users/ueli/Documents/semio). Read first: /Users/ueli/Documents/semio/CLAUDE.md, W/brief-lane-rules.md (all addenda), W/worker-feedback-wave-7.md (your row), the last 40 lines of W/coordination.md, and W/audit-A24-blocker-closure.md rows that touch your theme. W = this folder.

- No sub-agents. Everything in the foreground (no run_in_background, no Monitor: their children die with your turn). One heavy process (cargo, tsc, bun test of large suites) at a time; the coordinator has 32 GB, ~40 GB swap, load ~25.
- Never git-modify, never pkill/killall (kill only pids you started, after `ps -o command=`), never raise budgets/ceilings to get green, never edit live files. STAGE only: MY/<LANE>/stage/{stage.json,tree/...} in the same format as MY/h328/s1/stage (bases = live hashes of files you change). MY = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad.
- Before designing, grep live and the staged trees (SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad, MY) for existing work on your theme; extend it, don't duplicate. If an existing READY stage already covers it, say so and stop.
- Clean long-term solution: schema-first, test-driven (language-agnostic test case + a test that fails on live and passes on stage, Python oracle where applicable), concise, no comments in definitions, docstrings start with a unique emoji, en+de user text, cross-platform (macOS, Linux, Windows), no compatibility layers.
- Prove with `repo` commands (typecheck, test-file, cargo check of the smallest crate set); prefer worker gates.
- Finish: append one line to W/coordination.md: "**<LANE>/stage READY HH:MM (11/30)**: <path>, <what>, <proof>" or "<LANE> NOT READY: <why>". Write W/result-<LANE>.md (findings, measurements, stage, proof, open items). Do not close tickets. Report in ≤ 12 lines.
