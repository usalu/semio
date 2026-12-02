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

Addendum 00:10 (11/29) — `pkill` and `killall` do not exist for you. A lane ran `pkill -f "x"` by mistake at 00:05, a pattern that matches almost every process of the user. Never type either command, with any argument, for any reason. Stop a process only as `kill <pid>` with a pid you recorded yourself in a pidfile and re-checked with `ps -o command= -p <pid>` in the same command.

## Addendum 03:45 (11/29): typecheck before READY, local fallback allowed
- A stage is `READY` only after its stage-restricted land typecheck passed and its touched test files passed. Say where each ran.
- Workers have little headroom until the graph seals. When no worker answers within 3 minutes you may run on the coordinator, strictly one process at a time and only while the 1-minute load is below 45: the stage-restricted typecheck (budget-table mutex applies) and single touched test files via `repo test-file` on a proof overlay. Never the whole gate, never `repo land check`.

## Addendum 08:32 (11/29): NO MORE typecheck windows that edit the live budgets table
- Finding: every "typecheck window" (tc.sh and its copies) temporarily edits the LIVE file `🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🔣️.json`. That file is in the code identity of the fleet's sidecar roles and is replicated to all machines, so each window makes the roles restart ("code of the sidecar edited … restarting"): 20-29 restarts per hour on the coordinator all night, 370 of the last 400 edit notices name that file. Restarting roles drop the actions they hold ("the worker of the action no longer holds it"), which is why gates and proofs kept falling back to the coordinator, and why the graph service cannot start its read.
- From now on NO lane edits that live file (or any live file) for a proof, not even temporarily. The mutex `proof-slots/budget-table` is retired; a window that is running right now finishes and restores, no new one starts.
- Typecheck of a stage: (a) build a proof overlay that CONTAINS the budgets table as a staged copy with the rows you need and run the typecheck against the overlay (the land gate does exactly this without touching live: see how `landTypecheckV1` composes its overlay), on a worker through the fleet gate port (H220 did this: T/🧰️scripts/H220, "real overlay typecheck on g1-m15"), or as one process on the coordinator below load 45; or (b) if you cannot do (a) within 15 minutes, hand the stage over as `READY (typecheck by the train's gate)`: the train's gate typechecks in an overlay.

## Addendum 15:55 (11/29): new coordinator session (wave 1129b)
- The previous coordinator session ended ~15:25; its lanes H253-H259 died with it. Their stages stay valid. SP (above) is still the stage root for every lane; no mirror (the 15 GB copy was cancelled 16:20 because host free disk sat 2 GiB above the store reserve).
- Lanes of this session: H260+ (Sonnet executors), A20+ (Haiku audits). Same rules as above. Each result file names the inherited lane it continues.
- Worker feedback: blockers the workers report are the acceptance list. A blocker is closed only when the live fleet (store `S/origins/<origin>/…`, `repo fleet status --json`) no longer shows it.

## Addendum 16:07 (11/29): six proof slots
18 lanes share the slots; all four were taken continuously. From now on slots slot-1 … slot-6 exist (parallelism ≤ 2 each, unchanged). Hold a slot only while a proof actually runs (not while you merge or read); release at once after. A slot older than 30 min is stale: take it.

## Addendum 02:05 (11/30): landing trains first
Landing gates (H327 train A, H329 train B) are the critical path and were starved of capacity grants by lane proofs. Lanes: before any local proof heavier than one small bun test file, check `uptime`; if 1-min load > 22, wait (foreground sleep loop, ≤ 9 min per call) up to 30 min, then run at `nice -n 10`. Prefer worker gates for proofs. Never hold a capacity grant while idle.

## Addendum 03:05 (11/30): proof overlays never symlink into live
Three lanes (H333, H344, H345) wrote staged files into LIVE through symlinked proof overlays. Until H349's `repo` proof primitive lands: build overlays only by copying/APFS-cloning (`cp -c -R` on macOS) — never symlinks to live paths; before and after each proof run, hash the stage's base files in live and abort + report if any changed.

## Addendum 04:5x (11/30): proofs only via `repo land proof`
Once H349/stage is landed (W/result-H349.md), every proof of a stage runs as `repo land proof <stage-dir> -- <command...>`: it builds the private overlay (live + stage, no links into live except the shared .cache), runs the command under a capacity grant and refuses, naming the files, a run that changed a staged path of the live tree. No hand-made proof overlays, no scripts that link or write into the live tree, no proof by editing a live file. Until it is landed the 03:05 rule (copy/clone only, hash the stage bases before and after) stays.

## Addendum 06:50 (11/30): `repo land batch` ignores --dry-run
`repo land batch … --dry-run` APPLIES (incident H358 06:3x). Repair lanes never call `land batch`; check one stage with `repo land check <dir>`. Only the two trains (H352, H359) land. Fix pending in H361.

## Addendum 13:10 (11/30): logs only under the ticket-root generated folder
`wave-1127/🗑️generated` is not the ticket's generated folder and gets swept (H352/H359/H374 lost logs). Write logs to `T/🗑️generated/<LANE>/` (T = ticket root) or the scratchpad.

## Addendum 14:20 (11/30): land overlays as clones now
Run every `repo land check` / `repo land` with `SEMIO_LAND_CACHE=$HOME/.l-<LANE>` (H379 workaround): the overlay becomes an APFS clone on the data volume, so the cas-volume free-space wait no longer applies. Delete your `$HOME/.l-<LANE>` when your lane ends.

## Addendum 14:55 (11/30): at most 3 land checks machine-wide
23 concurrent `repo land check`s starved the sole lander (H380 silent 80 min, load 68). Every lane EXCEPT the lander H380 wraps each land check: `T/🧰️scripts/land-slot/run.sh <LANE> env SEMIO_LAND_CACHE=$HOME/.l-<LANE> repo land check …` (waits for one of 3 slots). Lanes with a check running now: let it finish, wrap the next one.

## Addendum 15:40 (11/30): landing first, staging second
The lander H380 fails on capacity-grant timeouts (memory short, load ~58) while 14 lanes run local proofs. Until the staged backlog has landed: lanes H385, H387, H389, H390, H393, H394 run NO land checks and no test suites heavier than one small file; finish design and staging, then write a "STAGED, check pending" line and stop. Repair partner H392 and H381/H382/H395 (landing-critical) keep their slots.
