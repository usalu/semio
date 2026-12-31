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
