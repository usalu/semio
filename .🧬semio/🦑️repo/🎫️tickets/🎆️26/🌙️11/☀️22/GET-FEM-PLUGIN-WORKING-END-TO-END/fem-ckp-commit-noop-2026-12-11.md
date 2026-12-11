# 3d.ckp.commit-noop FAIL (h1211a) - triage 2026-12-11

Verdict: the app is correct, the check was racy. Row aria-disabled, button disabled, reason "Nothing to commit: make an edit first." on row and button all held in the failing run (parts true,true,true,true,true,false,true).

Only failing part: "document commands 0->1". `docOf` filtered out `Panel` commands and counted everything else as a document command. The one extra command was `Set Active Example`, written asynchronously by the boot example selection; it landed between the before and after history reads (h1210e saw 1->1, h1211a 0->1). It is not a checkpoint.

Fix (root): `matrix-v3/checks-core.mjs` `ckp.commit-noop` now counts only checkpoint commands (`/Checkpoint/i`) before vs after, which is exactly what "no checkpoint is written" asserts; observed text says "checkpoint commands a->b (all commands x->y ignored)". No app change.

Verification: `node matrix-v3/run.mjs 3d --only ckp --out 🗑️generated/ckp/2`: 6/6 PASS (commit, commit-noop, create-alternative, switch-alternative, checkout, boot). Earlier run ckp/1 (before fix) also passed, confirming the race is intermittent.

READY (TS live)
