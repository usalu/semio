# 🧭 Restage Brief (12/05 20:30)

The precheck at 20:25 lists about 30 queued stages that conflict with live after today's lands. RS lanes 68, 69 and 70 restage them before the train reaches them.

All rules and addenda of `W/brief-restage-1204.md` and `W/brief-wave-1204b.md` apply. Short form:
- No sub-agents, and every command runs in the foreground.
- Stage only; never edit live files. No git writes, no worktrees, no `pkill` or `killall`.
- `cd` explicitly with `&&`, and use `/usr/bin/grep`.
- Heavy proofs run only through `T/🧰️scripts/proof-slot.sh <LANE> <cmd>`.
- Never touch an in-flight stage. Do not close the ticket. Delete only your own `T/🗑️generated/<LANE>`.

Method:
- Restage the **root** conflicts first. A root conflict is `conflict:` or `live-gone:` against live.
- Then rebase each `chain-conflict:<path>@<id>` successor's same-path file onto the new tree.
- Bump the ids, and make one atomic queue write per group: re-read `queue.txt`, `solo.txt` and `train.log` first, then write a tmp file and `os.replace` it.
- Rewrite every `after` that names an old id.
- If live already does what a stage wanted, drop that file or the whole stage.
- Prove on the chain (addendum 07:50): stage-restricted tsc plus the stage's test files. Live reds don't count.
- A stage you cannot make green gets `HOLD-<LANE>` and a reason.
- The precheck (`python3 ../precheck/conflicts.py queue.txt 300 ../../🗑️generated/H403/train.log` from `T/🧰️scripts/H403`) must print OK for every stage you own.

Deliver `W/result-<LANE>.md` (one line per stage), one line in `W/coordination.md`, and a report of 10 lines or fewer.

Owners:
- **RS68:** H461i, L5c and G1n, and their successors H478g, A1l, MM1a5, MM1b6, MM1e8, MM1c-a8, MM1g-a7, HR2b2h, HR2b4d, JH2a7 and JH2b8.
- **RS69:** N3f, SA1h, LT2b, GI1i, TY2f, N7e and A1Rd.
- **RS70:** SC1s2f, SC1b, SC2s3e, SC3s2e, SC4s1d, SC5s2d, FV2b2, RR2b and RR3a.
- **Not yours:** WM1 (RS66), F3b7 (F4), CS1 and FS2c (RS65), FX18g and LR2a (RS67).
