# 🔁️ Passes of one dependency refresh, 30 December 2026

Source: `.cache/f/runs/20261230T140130696Z-36670-h18o1a/output.log` and `📦️dependencies/💾️storage/🟦️.ts` (`runJavascriptDependencyStoreProducerV1`, short "producer"). Times per phase are the coordinator's measurement (10 s resolution). The assignment of log passes to callers is **inferred** from the order of the log and the code; the log carries no caller names and no scope in these counters.

The producer runs twice per refresh: a **build** phase (installs, ready receipts), then the bindings gate (a wait in which others act), then a **publish** phase (moves the checkout's bindings). Six scopes.

| Phase (time, passes) | Caller | What it proves | Guards against | Needed or repeat | Why |
|---|---|---|---|---|---|
| javascript-installed-paths (2,150 s, 21) | producer, after each install | the installed tree has only admissible paths; a ledger is sealed | a bad install | needed | first full look at what was just written |
| same | fleet request scan (`fleetRequestOf`), fleet restore, adoption | inventory for the pack, the restored or adopted tree | a pack or donor that differs | needed (not a check of the same thing) | it produces or compares content; folding it into the scan above is a change in fleet code, not made |
| same | producer, closing loop over all scopes, build phase | the tree still is what was installed | the installs of the later scopes (shared cache, hard links) and other processes | needed | many writes and much time lie between; ledger rows written right after an install are marked too young to vouch, so the full scan runs again (inferred from `installedThresholdNsV1`) |
| installed-paths:ledger (280 s, 12), publish phase | producer, loop over existing generations **and** again closing loop over all | as above | changes during the gate wait | first: **repeat** when nothing is fresh; second: needed | the two follow each other with no write and no wait between them; **cut**: with nothing fresh only the later one runs. With fresh scopes both stay: the first gates the ready receipts |
| store-input-replay (1,212 s, 10) | `stage…DescriptorGroupV1` after writing | staged inputs have the expected bytes | a torn or changed write | needed | state after a write |
| same | `fence` / `finalFence` (full fences) | custody, inputs, preservation source, staged inputs, held capsules unchanged | other processes | needed | already budgeted (`fenceDueV1`: "full 6, skipped 24" in the run); the forced ones stand before the ready verification and after the binding writes |
| workspace-edges (1,665 s, 6) | `publishJavascriptDependencyExportsDescriptorV1`, once per fresh scope | writes the exports of one scope | none, it is production | needed | one pass per scope (6 scopes, 6 passes), no repeat |
| store-stage (1,631 s, 1) | staging of all inputs | production | none | needed | once |
| publish-binding (930 s) | publish loop | each binding moved, endpoint fenced, full fence every 64 | a moved endpoint | needed | once per binding |
| rechecking-preservation-source (200 s, 12) | first read `prior`, then every full fence | the checkout endpoints are as recorded | other processes | needed; **one in doubt, kept** | in the build phase the first fence follows the `prior` read directly (about 17 s); in the publish phase a gate wait lies between. Not cut: it needs a phase-dependent fence for little gain |
| generation-verify (181 s, 12) | `writeJavascriptDependencyGenerationReceiptV1` per scope | capture, then proof of the captured receipt against the tree | a change during the capture | needed | the second look is the guard |

## What the cut brings

About 6 of the 12 ledger passes, about 140 s of 13,712 s (**inferred** as half of 280 s; not measured, no refresh was run). The brief's "five complete passes over the store inputs" are the stage write check and the budgeted fences, each after a write or a wait: none is removed.

## Where the larger gain would be (not done, not proven)

- The closing full scan of the build phase repeats the post-install scan of every scope only because a fresh ledger cannot vouch. Sealing the ledger once, at the closing scan, or letting the ledger settle, would need a new argument about the guard.
- The fleet pack scan walks a generation that was just scanned.
- The workspace edges and the store stage (3,300 s together) are production, not checks: they are the place to make the work itself faster.
