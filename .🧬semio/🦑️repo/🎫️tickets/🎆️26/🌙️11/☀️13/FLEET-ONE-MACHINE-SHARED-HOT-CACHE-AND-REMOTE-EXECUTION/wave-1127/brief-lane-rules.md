# 📏 Lane Rules (wave 1127, from 19:30 on 11/28)

Repo root /Users/ueli/Documents/semio. Paths:
- T = .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/
- W = T/wave-1127/
- SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/

You work autonomously, never ask, use no sub-agents. You STAGE only; the landing train lands.

Staging:
- Never edit live source files. Copy each live file right before editing into SP/<lane>/<stage>/ in the landing tool's stage format (`repo land --help`, `repo land checkout`; a landed example: SP/H124/stage-A; `stage.json` with base hashes is required). Never hardlink.
- Check W/landing-queue.md for staged changes that already touch your files; base on the newest staged version and say what you supersede or must land after.
- First line of W/result-<lane>.md: `ready to land: <absolute stage path>` plus "gate check pending (train)" and land order, or `not ready: <reason>`. Keep the file current as you go; retire at about 230k context with what is done and what is left.

Proof:
- No build, test, typecheck, cargo or `repo land check` on the coordinator (load 50–120, swap full). Prove on idle fleet workers only: copy the staged files into a proof folder inside the ticket (T/🧰️scripts/<lane>/proof/, short paths), which the replica carries to workers (wait 30 s), with imports pointed at proof copies or live files, and run through the production test-file remote port. Reference scripts: T/🧰️scripts/H141/make-proof.py, offload-proof.ts; T/🧰️scripts/H155/prove.sh and typecheck-window.sh (real land typecheck on a worker; it edits the live file-budgets table temporarily — restore byte-identical). Carry Python oracle files and staged schemas into the overlay.
- At most four lanes prove at once: before a proof batch take a slot with `mkdir W/proof-slots/slot-N` (N 1..4), write lane id and `date +%s` into `slot-N/owner`, run with parallelism ≤ 2, then `rm -r` the slot at once. No slot: sleep 60 s, retry, do staging work meanwhile. A slot older than 30 min is stale: take it. Delete your proof folder when a batch ends.
- Say plainly what was proven on a worker, what was only read, and what never ran.

Code (CLAUDE.md): clean long-term solution, no compatibility layers, no legacy paths, no migration scripts left behind, schema-first, test-driven with at least one language-agnostic fixture test validated by an independent oracle (Python) for table-shaped rules, tests deterministic and load-independent (injected clock, fakes), a test must observe something (no source-grep tests), concise code, no comments inside definitions, docstrings start with a unique emoji, user-facing text bilingual en/de with no default language, progress and cancellation for expensive operations, no new runtime dependencies, cross-platform (macOS, Linux, Windows), paths ≤ 256 characters. Never raise a budget, ceiling or ratchet to get green.

Process rules: no git command that modifies the repo or working tree; no worktrees; never edit AGENTS.md; never pkill/killall (record pids, stop only your own after checking `ps -o command= -p <pid>`); no self-matching `pgrep -f` waits; no `..` traversal or globs over /private/tmp in commands; never `repo dashboard`; cd explicitly in every Bash call; macOS has no `timeout`; temporary output only under W/🗑️generated/<lane>/ (delete at the end; never touch other lanes' folders); do not close the ticket.

Addendum 20:00: proof slots turn over within minutes (side sessions use them too). All four taken is not a reason to stop: sleep 60 s and retry for up to an hour, doing staging work in between. A stage whose tests never ran is not finished.

Addendum 20:15: two lanes stalled on a permission prompt because a command contained `cat /private/tmp/claude-501/*/<id>/scratchpad/../../../../../dev/null`. Never append such a fragment to a command: no globs over /private/tmp, no `..` segments, no reading of /dev/null. A stalled lane loses its turn.

Addendum 21:00 — the typecheck window is exclusive. The script T/🧰️scripts/H155/typecheck-window.sh edits the LIVE test file-budgets table (`🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json`), which every test-file run on every machine reads. Two lanes doing that at once left the table out of order around 20:50 and EVERY test file on the fleet was refused ("test file budgets are invalid: paths are not in order"). From now on: before running a typecheck window take the mutex `mkdir W/proof-slots/budget-table` (atomic; write lane id and `date +%s` into `budget-table/owner`), hold it only for the window, verify after restoring that the table is byte-identical to what you found (`cmp` against your saved copy) and still valid (paths strictly ascending), then `rm -r` the mutex. Mutex taken: wait and retry every 60 s; older than 20 min is stale — but first restore the table from the owner's saved copy if one exists. Never leave a proof row in the table.
