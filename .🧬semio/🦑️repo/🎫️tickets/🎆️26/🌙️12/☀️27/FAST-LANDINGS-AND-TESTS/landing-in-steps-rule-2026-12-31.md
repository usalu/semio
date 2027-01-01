# 🪜️ Landing in steps: the rule since 31 December, 19:55

**Rule.** Step 2 (a program that loads a new file, or a new text of a table) lands only when EVERY receiving machine has step 1. No exception because a machine is slow.

**Why (read by change-sets in the installed sync, `🛬️engine-follow`, `apply_class`, `select_behind`).** A receiving Mac applies source files NEWEST FIRST. Whatever is sent later overtakes what was sent before. A step 2 landed early arrives on a slow Mac BEFORE step 1, and its agent, its `ready` role or `repo` itself loads a program whose file is missing.

**A trap that nearly caught us (measured 19:51).** g1-m21 had everything up to 17:17 and none of 59 new files since 18:41. That looks like "reads in order, only far behind". It is the opposite: newer files kept overtaking. A long queue says nothing about order. A measurement of what is there does not show the rule behind it; read the code first.

**So:**
1. New files that others need land LAST of all before a wait; nothing else lands or goes out in bulk meanwhile, ticket files included.
2. If a Mac lacks one after ten minutes: publish step 1 once more, unchanged. Do not wait longer.
3. Look with `receivers-have.py <step 2 stage>`: only machines that lacked something are asked, every five minutes at most.
4. A changed file that loads its new file late (`await import`, behind a condition) can be an exception, by the word of the coordinating session, with the reason written into the landing.

## Added 20:05: newest first holds within ONE PLAN (read by change-sets, d9a463a0f42, `🔄️engine-refresh/🛬️follow/🦀️.rs:69-83, 107, 157`, `🛬️engine-follow/🦀️.rs:633-684`)

- A Mac makes a plan of everything it has read: source files, other files, git's objects, each newest first. It works the plan off to its end. What it reads meanwhile waits for the next plan.
- So a new version of step 1 does not go to the front at once, only when the next plan begins. On a Mac at the tail of a long plan that can take hours.
- "It has something newer than step 1" does not prove that it has step 1. Only the files themselves do.
- "Step 2, then step 1 once more" (proposal of change-sets) protects only if both fall into the same plan. A plan that begins between the two reads them apart. Open question to change-sets whether the code prevents that; until then not used.
- Point 2 of the rule above ("publish once more, unchanged") does not work: the hub refuses a text that is already the newest. It takes a real new version (`newest-again.py`).

## Added 1 January, 00:47: "arrived" is not "in use"

- After a landing that changes how Cargo builds, send a TINY CARRIED BUILD to the Mac (5 to 30 s) and read the name of the cache program in its log (`rustc-wrapper-<sum>`). The name proves that the change is in use (remote-exec, play, lean-builds; g1-m10 and g1-m07 at 00:23).
- `promoted.json` does not prove it: its time is that of one program only (`🏃️task`). After the macro stage it said nothing on Macs that used the new program already.
- A Mac whose sync joined our lines into its author's text shows a name of its own (g1-m22: 452f0bc5…). That is neither the old nor the new one and needs a trial of its own.
- "Step 1 once more, last" (points 3 and 4 of the evening) is NOT a protection and is struck: on g1-m21 step 2 stood 20 minutes before the new text of step 1 (change-sets, trial of 20:08).
- g1-m11 and any other Mac with `stage: "sync-paused"` in `activity.json`: before its sync is switched on again, look which steps it lacks. Newest first, it would take the last step before the ones it needs.
