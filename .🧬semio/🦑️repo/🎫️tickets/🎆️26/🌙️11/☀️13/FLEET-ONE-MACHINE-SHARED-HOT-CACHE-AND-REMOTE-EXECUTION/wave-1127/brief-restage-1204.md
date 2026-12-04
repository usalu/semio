# 🧭 Restage Brief (12/04 07:10)

Lane QR2 (`W/result-QR2.md`) found that about 40 queued stages would be refused as **stale**: live edited the same lines, a base is unrecoverable, or a live file is gone. Each refusal costs a 2-hour batch slot. The RS lanes restage these stages onto the current live tree before the train reaches them.

All rules of `W/brief-wave-1203.md`, and the briefs it names, apply. Read it first. Short form:
- No sub-agents, and every command runs in the foreground.
- Never edit live files; stage only.
- No git writes, no worktrees, no `pkill` or `killall`.
- `cd` explicitly in every Bash call, and use `/usr/bin/grep`.
- Do not close the ticket, and never pass a path list to a scripted `rm`.

## Method per stage
1. Read the stage's `stage.json`, its `W/result-<LANE>.md` (for its intent) and its section in `W/result-QR2.md`.
2. **Chain rule.** Some stages are stacked on an earlier queued stage: their base for a path is that stage's tree file, by design (see `W/result-RV1.md`). If the earlier stage is still queued and holds the path, that base is correct. Leave it, and note it as chain-dependent, not stale.
3. If live is missing a file the stage only creates, the base must be `null`. If the file is created by an earlier stage in the chain, keep it chain-dependent.
4. For a real conflict, do a 3-way merge with `git merge-file -p <stage tree> <base> <live>`. Hand-resolve every hunk so the result keeps the stage's intent and also keeps what peers landed on live. If live already does what the stage wanted, drop that file from the stage, and drop the whole stage if nothing is left.
5. For an unrecoverable base, rebuild the change as a diff of intent onto live: compare the stage tree with live and keep only the stage's purpose.
6. Write the live bytes to `base/<sha256>` and update `bases`. Make every write atomic (write a temp file, then rename).
7. Bump the id suffix (`X` → `Xb`, `Xb` → `Xc`) in `stage.json` and in the queue line. Edit the line in place. Then rewrite every `after` column in `T/🧰️scripts/H403/queue.txt` that names the old id. Keep titles to 200 characters or fewer.
8. **Never touch an in-flight stage.** A stage is in flight if its path appears on a `START` line in `T/🗑️generated/H403/train.log` that has no `END` yet. Re-check this right before every queue edit.

## Proof
- Use one overlay per lane at nice 15 with `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, and reuse it for every stage in the lane.
- Run the stage-restricted typecheck and the touched test files only.
- The load is about 45, so run one process at a time.
- Delete the overlay at the end.

## Deliver
- Write `W/result-<RS lane>.md`, with one line per stage: restaged id, chain-dependent, dropped, or not ready (with the reason).
- Append one line to `W/coordination.md`.
- Report in at most 10 lines.
