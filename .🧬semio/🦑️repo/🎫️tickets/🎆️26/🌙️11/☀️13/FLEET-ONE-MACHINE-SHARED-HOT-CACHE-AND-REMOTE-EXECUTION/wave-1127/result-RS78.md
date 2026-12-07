# RS78 (12/06): restage of queue positions 1-60, in place

Scratch: /Users/ueli/semio-wave-sp/1206/RS78 (copies, q.txt, chain.sh). Tools: 🧰️scripts/RS78-*.{sh,py} (step, install, nulls, takelive, union, basecheck) on top of RS77-rebase2/tokmerge/resolve/final. Precheck used in landing order (RS79 made it the default; PRECHECK_ORDER=after in conflicts_core.py is my earlier equivalent switch, harmless).

## Per stage
- RX1e: OK. Conflict vs live and then vs PS1a/H445A0q typed wait: kept the typed waitLineV1 notice, re-applied the infrastructure retry (hinted delay, tries).
- GVF1c: OK. gates conflict with TG6: took live for three unrelated limits hunks (the stage tree had dropped worker-class budget refusals by accident); batch import merged with H445A0q (landAdmissionWaitV1).
- OPS1e: OK. cache sidecar: took live (progress/startupScan), re-applied collectOffLoop:true.
- DG1f: OK. schema (owner + migrationReceipt) and cache-gc command (bounds + abandoned machine state) merged.
- GI1k: gates (frozen tree, guard env, toolRoot/machineRoot) and tests merged. Still flagged only chain-conflict baseline@FX18h: FX18h itself conflicts with live (not mine, RS79 range).
- LB1e: OK (doc comment token-merge). BS1d: OK (gates token-merge, tests gate takes stage's judgedTests). 
- FO1e: OK. Store: bound check moved by RC1i into the host branch; re-applied transient exemption with remoteCacheBlobExceedsBoundV1 there. Tests union, schema token-merge (passMilliseconds + uploadRoundMilliseconds). Queue: after TC1q added (its base includes TC1q's schema; the chain tool refused FO1e without it).
- N5f: OK. offload (retrying probe + breaker failure + leave), unit-cache client doc. Queue: after GVF1c,FO1e,RC1b.
- H445A0q: OK. d.mts union. Created files had no `bases` entry (16 files), so successors saw `live-gone`: explicit null bases added. Same for H445A1f (4), H445Be (4).
- H445A1f: OK. awaitHealthyTreeV1 typed wait re-merged with EH1a settle logic (settled outcome, defer.settling/settled texts, wait.broken/defer.waiting texts dropped). Quiet cadence is now the poll cadence (EH1a tests allow < +poll).
- H445Be: OK (probes rule union wait|watch, sidecar imports union). H448a12: OK (owners gate re-applied beside TG5's typecheck call; the frozen-baseline test that came from GI1k's tree removed from its tests).
- AW1a, FS1b: OK in landing order, no change needed.
- Knock-on HR1d (cache@OPS1e, store@FO1e): restaged, OK (uses remoteCacheStorePolicyV1().blobExceedsBound in the host branch).

## Still failing
- DG1d: snapshot@SC5s2e. The SC chain (SC1s2g..SC5s2e) and WS1f/CS1b conflict on snapshot/🟦️.ts and so lack CS1b's dry-run features DG1d is built on; DG1d is consistent with its own chain, fix the SC chain first.
- GI1k: FX18h (live conflict on baseline).
- IN1d, GT1d, TR1a2: IN1d conflicts on gates/schema with H469d (conflict itself on FS2e/WM1b, RS79 working there); its tree is consistent with BS1d, so it should merge once H469d is restaged; GT1d/TR1a2 follow.
- RL1b (cargo conflict on live) is not in my slice.
- Coordinator tip checked: base/<sha256> files exist for every declared base in my slice (only H445Be has 3 chain bases without file, resolved through predecessor trees); nothing to copy.

## Proofs
Precheck (landing order) only. One `repo stage chain` attempt for RX1e (proof-slot RS78, chain.sh) refused at FO1e schema before I added `after TC1q`; no re-run (load 53). No tsc or tests run: all restages UNPROVEN, notably the H445A1f wait/settle merge, H448a12 gates merge and FO1e store change.
