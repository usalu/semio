# 🧯 Brief: Red Test Repair Lanes (H135–H139, 11/28)

You are one of five lanes repairing the 269 bun test files that are red on the real runner (H128's baseline). Work autonomously, never ask, no sub-agents. You STAGE only; lane H129 lands.

Paths (repo root /Users/ueli/Documents/semio):
- T = .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/
- W = T/wave-1127/
- SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/
- Data: SP/H128-data/chunk-<n>.txt (your files, tab-separated path and H128's class), SP/H128-data/merged.jsonl (runner tail per file; grep by path), W/result-H128.md (method, classes, how the offload census ran, the Original-custody finding).

Your chunk number and lane id are in your prompt. Only touch test files of your chunk; product files only when the product is the bug.

Per file:
1. Re-run it through `repo test-file <path>` (the real runner; raw `bun test` is wrong here). The coordinator is overloaded: prefer the offload to an idle fleet worker (see result-H128 for the invocation and for `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`). If it is green now, record "green now" and move on.
2. Decide from the failure and from `git log -p -3 -- <product file>` (read-only git is fine): did the product move on (test is stale) or is the product wrong (bug)?
   - Stale: bring the test to the current contract so it again asserts real behaviour. `stale:original-custody` (the product now demands an Original envelope/receiver): supply it through the product's own test helper, one helper shared per domain and placed next to the tests that use it, not copies per file. Never weaken an assertion to get green, never skip, never delete a test whose behaviour still exists; delete only tests of removed behaviour and say so.
   - `env:*` (the test depends on the checkout root, git, an unreplicated empty directory, a toolchain): make the test build its own root/fixture or declare its need through the runner's declared capability, so it is green on a worker and in the land overlay.
   - Bug: fix the product at the root, minimal and clean; if the fix is larger than about an hour, do not start it: list it with file, line and evidence.
3. A test must observe something (no source-grep tests, no empty assertions) and be deterministic and load-independent (inject clocks/timers; no wall-clock sleeps).
Code rules: no compat layers or legacy paths, schema-first, concise, no comments inside definitions, docstrings start with a unique emoji, bilingual en/de for user-facing text.

Stage: copy each live file right before editing it into SP/<lane>/stage (same relative path; never hardlink; peers edit live, so re-read). Prove each changed test green through `repo test-file` against the staged content (the `repo land` check/dry-run mode runs gates on an overlay — see `repo land --help`; do NOT land). Split into several stages (stage-1, stage-2, …, at most about 20 files each, grouped by domain) so one red does not block the rest.

Keep W/result-<lane>.md current as you go (you may be cut off): first lines `ready to land: <absolute stage path>` per finished stage; then a table file → verdict (green now / stale fixed / env fixed / bug fixed / bug listed / not done) with one line of cause. Retire at about 230k context with a summary of counts.

Rules: no git command that modifies the repo or working tree, no worktrees, never edit AGENTS.md, never pkill/killall (kill only your own pids; never wait with `pgrep -f name` inside the waiting shell — it matches itself; use a pidfile), never `repo dashboard`, cd explicitly in every Bash call, macOS has no `timeout`, temp output only under W/🗑️generated/<lane>/ (delete at the end; never touch other lanes' folders), do not close the ticket.

## Addendum 15:45 — no gate checks on the coordinator
Load is ~120 and the landing train's own checks go red on load alone. Staging lanes MUST NOT run `repo land check` (or any typecheck/test run) locally on the coordinator. Prove tests and scoped typecheck only on idle fleet workers through the offload path; record the worker and output. Mark the stage `ready to land` with "gate check pending (train)"; the train runs the single local check.

## Addendum 2 — proving staged content on a worker today (H141's method)
Workers only see the replica of the checkout, not the scratchpad. Until H142's overlay offload is live: copy the staged files into a `proof/` folder inside the ticket (`T/🧰️scripts/<lane>/proof/…`, which the replica copies to workers in ~1 s), with relative imports rewritten to the absolute live paths (or to sibling proof copies for staged product files), then run those proof test files on idle workers through the production remote port. Reference implementation: `T/🧰️scripts/H141/make-proof.py` (builds the proof overlay, rewrites imports) and `T/🧰️scripts/H141/offload-proof.ts` (runs files on idle workers only, never locally; resumable JSONL). Copy and adapt them into your own `T/🧰️scripts/<lane>/`. Keep proof paths short (256-char limit) and delete your `proof/` folder when done. Caveat seen by H141: a staged module loaded next to live code that holds its own instance of the live module can give overlay-only failures; say so when that is the cause.

## Addendum 3 — process control
Two lanes used `pkill -f` against their own script. This is forbidden without exception (other agents and 50+ replicated machines share process names). Record the pid when you start something (`echo $! > pidfile`) and stop it with `kill "$(cat pidfile)"` after checking `ps -o command= -p <pid>` shows your command. Never raise a budget, ceiling or ratchet to get a test green: split or fix the code instead.

## Addendum 4 — at most four lanes prove on workers at once (audit A11)
The fleet stopped taking proofs because too many lanes proved at once. Before any worker proof run, take one of four slots: `mkdir W/proof-slots/slot-N` for N in 1..4 (mkdir is atomic; the first that succeeds is yours), write your lane id and `date +%s` into `slot-N/owner`, run ONE proof batch with parallelism 1–2, then `rm -r` your slot at once. No free slot: sleep 60 s and retry; meanwhile do reading/staging work. A slot whose owner timestamp is older than 30 min is stale: remove it and take it. Never hold a slot while editing. Delete your `proof/` folder as soon as a batch ends (leftover proof folders make worker trees report "diverged").
