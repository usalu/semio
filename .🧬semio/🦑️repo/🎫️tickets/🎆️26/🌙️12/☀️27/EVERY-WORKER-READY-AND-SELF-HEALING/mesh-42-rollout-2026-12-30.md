# 🧭️ How mesh 42 gets onto the workers (plan, nothing done)

30 December 2026, 19:46. "Tried" = `mesh-42-rollout-trial.py` in a scratch folder with made-up store and keys (exit 0, service step left out). "Read" = read in the source. "Inferred" is marked.

## The three things to know first
1. **Once 42 has landed, any worker can take it by itself, at a time nobody chooses.** Corrected 20:17; before, this page named two machines. Three ways lead there:
   - The running helper writes the new file when the number it has in memory equals the installed one (tried). By the start of its helper that is **g1-m06** for sure enough (18:05, number 41). g1-m03 (02:44, number 40) has probably taken 41 this morning and then no longer matches (inferred).
   - Any `repo` command on a machine whose mesh service does not answer at that moment, or whose own entry is missing, starts a new enrolment, and that installs (read: `🛰️ensure`).
   - The start program does the same at a start of the sync (read: `🥾️entry/🟨️.mjs:399`).
   - Evidence that this happens: the hub has 41 since 08:57 today, although its helper is of 28 December and would have refused it.
2. **Nobody can run `provision` on a worker from here** (read): the fleet's remote verbs have none. From the hub the only way to a new helper is the verb `restart-replica`, which restarts the sync and with it the helper. The helper then reads the text of the checkout.
3. So "42 without restarting anything" exists only for a person at that machine, and we ask nobody to do that.

## What `provision` does
| Question | Answer |
|---|---|
| Keys | Makes or rotates them only by their age; 42 leaves existing keys, `authorized_keys` and the sshd settings as they are (tried) |
| Service definition | Same text in 41 and 42 (compared), so the mesh's own ssh service is not restarted (read: only a changed text restarts it) |
| Running sync | Not touched (read) |
| Running helper | Not touched (read). An old helper leaves program and schema 42 alone, but writes its old start script `mesh.sh` back each round (tried). Harmless: 42 still loads. The new script only clears five test variables |
| Receive-only machine | The same: it writes the mesh folder and its own entry in the store, and does not ask whether the sync sends (read) |
| Halves | Order: schema, start file, copied files, program (read). For a moment an old program lies beside the new schema; a remote call in that moment can fail. Not seen, not tried |

## Does 42 harm unsent work? (read by a second reader, page `mesh-42-and-unsent-work-2026-12-30.md`)
- **Tracked files with unsent edits:** 42 deletes, moves and overwrites none, and it does not restart the sync.
- **Set-aside copies (`.cache/f/lost`):** the rule is the same as in 41: older than 2 days, and only when the journal in the hub's store has the same content; what was never sent is kept. m03 and m06 use the hub's store over the network (measured), so "sent" means "is on the hub". **But 42 reaches this step more often:** it frees less in the steps before (it no longer thins backups and keeps more cache folders). Both machines have about 10 GiB free, below the 24 GiB where the step begins. So more sent copies go, no unsent ones.
- **Same as in 41:** build output that git ignores (never sent by design), day-old files in `.cache/f/runs`, `task-logs`, `tmp`.
- **Wider in 42:** another machine of the fleet can read an unsent file of up to 64 MiB when it asks for it; with 41 the limit is 1 MiB. Nothing is sent without a call.
- Not settled: whether the content of an old sent copy is still in the store after the store's own clean-up.

## Before landing
- The user's yes for 42 on **all** machines, those with unsent work included (g1-m02, m03, m06, m08, m11, m17, m20, m22). There is no switch today that holds it back on single machines.
- Why it does not harm unsent work, and the one thing that gets wider: next section.
- `mesh-42-stage`: sum 5b359727ac97544100095d9fee101c159b087b80b142be6854212a22bcea3688 (20:12, joined with the setup-folder class on live). Still owed: `would-promote`, types.
- The way back lies ready before the landing: today's text as number **43** (tried: 41 does not come back over 42, 43 does). It travels like 42: at once where the helper has the same number, elsewhere with a restart.

## Order
| Step | Machines | How | Check before going on |
|---|---|---|---|
| 0 | g1-m06 at once, any other at a time nobody chooses | by the landing itself | see below, plus: number of unsent files unchanged |
| 1 | g1-m21 (75 GiB free) | `restart-replica` | see below, then one hour of waiting |
| 2 | g1-m18 (18 GiB free) | `restart-replica` | same |
| 3 | g1-m07, m10, m14, m15, m16 | one after another, ten minutes apart | same |
| 4 | g1-server | only in a quiet hour, on the word of the main session: its sync feeds everybody | same, plus no pause of the deliveries over five minutes |
| 5 | g1-m02, m08, m11, m17, m20, m22 | **not at all while they hold unsent work** (a restart is forbidden there). They take 42 with their next ordinary restart | same |
| never | g1-m01, m04, m05, m09, m12, m13, m19 | no order for them; they take it with their own next restart | |

g1-m16 only when it takes work again. Better together with a restart that is due anyway (the next sync program), then steps 1 to 5 cost nothing extra.

## Check after each machine (all from the hub, reading only)
1. `call <machine> status` answers, and names `gateVersion` 42. 41 and older send no number, so a missing number means: not there yet.
2. The sync reports again within five minutes; its process is a new one in steps 1 to 4 and **the same one** in step 0.
3. The worker is ready again within ten minutes.
4. No new `closure` or `sshd` notice in its `mesh.json`; every peer that reached it before still does.
5. `call <machine> collect` is **not** run for this: it deletes.

One failure stops the row. A machine that no longer answers calls still has its sync, so 43 reaches it as a file, but it installs it only if its helper has the number 42 in memory (after a restart it does).

## Not run
A real `provision` with the service step; Linux and Windows; a remote call in the moment of the change; the reading of the numbers in the helpers' memory.
