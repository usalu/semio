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

## Addendum 16:30 (12/04): conflict precheck
Before queueing or after any restage, run `cd T/🧰️scripts/H403 && python3 ../precheck/conflicts.py queue.txt 200 ../../🗑️generated/H403/train.log`. It prints `OK` or the real problems per queued stage: `conflict:` (3-way merge fails), `no-base:` (base blob missing), `new-exists:` (a created file exists on live with other bytes), `live-gone:` (fine if a chained predecessor creates it). Chain bases (a base equal to another queued or in-flight stage's tree file) are skipped.

## Addendum 21:05 (12/04): chain bases need a declared order
RS22 found real conflicts that the precheck had hidden: a base matching *any* queued stage's tree file was skipped as a chain base. Now a base counts as a chain base only when it equals the **same path's** tree file of a stage that lands **before** it: a running stage, or one reachable through the stage's `after` ids, transitively. `pick-batch.py` and `precheck/conflicts.py` both apply this rule. If your stage chains on a predecessor, list that predecessor's id in `after`. Then the precheck stops flagging it, and the train keeps the order.

## Addendum 03:10 (12/05): the precheck simulates chains on live
`precheck/conflicts.py` now replays every chain on live (PC1). It also counts as running only the batches that have a START line and no END yet; before, every stage that had ever started was counted, including landed ones.
- `chain-conflict:<path>@<id>` means the simulated merge fails at stage `<id>`. Restage that stage first, then rebase each successor's same-path file onto its new tree.
- `chain-no-base:` means a base blob is missing somewhere in the chain.
- A stage is restage-ready only when the precheck prints OK for it.
- Held lines carry `HOLD-<lane>` in their `after` column, so the runner skips them. The owning lane removes the hold in the same atomic write that requeues the restaged id.

## Addendum 06:00 (12/05): stage titles of 200 characters or fewer
The changeset schema refuses any stage whose `title` is longer than 200 characters. The land refuses it, and so does `repo stage chain`. Eight queued stages broke this rule. The precheck now prints `title-too-long:<n>` for them. Keep every title at 200 characters or fewer when you stage or restage.

## Addendum 07:50 (12/05): prove on the chain, not on live alone
In B023046, L2d was refused after 7 h. Its tests import `fieldValueV1`, which no stage that lands before it exports. The precheck merges files, so it cannot see missing exports. Before you queue or requeue:
- Build the stage's whole chain with ST1's `repo stage chain <stage> --queue … --flight …`, through a boot overlay that holds `/Users/ueli/semio-wave-sp/1204/ST1/stage`. The chain is live, plus what is in flight, plus every `after` predecessor, plus your stage.
- Run tsc restricted to the chain's files, and every test file of your stage, on that overlay.
- If `--flight` throws on a predecessor's title over 200 characters, report it. Do not drop that stage silently.
