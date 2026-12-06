ready to land (precheck OK, no tsc: no proof slot requested, heavy load): SR2j, GI1i, LB1d, WS1f, RT1g. Stages stay at their old dirs; B160034 stages untouched, no live file touched.

# RS63 (12/05 16:00): hand-merge of five stages onto live
Each conflicting file: refined (token) merge reviewed by diff against live, written as the new tree file, base = live blob (`base/<sha>`), id bumped, queue id and every `after` renamed (backup `T/🗑️generated/RS63/queue.before-RS63.txt`).
- SR2i -> SR2j: observation `.d.mts` = live minus the `requireCurrentObservationV1` declaration (live already declares `requirePinnedImplementationFactsV1`, so the stage's second copy is dropped); fixtures json = live minus the `requireCurrentObservationV1` row. `.mjs` merged clean. LR2a and RT1g `after` -> SR2j.
- GI1h -> GI1i: overlay `🟦️.ts` merged: guard import, `guard`/`originals` ports next to live's `synced`, originals capture, guard install, `landBuildBaseTreeV1`; live's `visit`/`synced` kept. TY2f `after` -> GI1i.
- LB1c -> LB1d: overlay file re-merged (base GI1h old tree, ours LB1c tree, theirs new GI1h tree) and rebased onto the new GI1i tree file (chain base); `after` GI1i. BS1c `after` -> LB1d (its bases on LB1 trees are unchanged).
- WS1e -> WS1f: snapshot `🟦️.ts` merged with live's progress plumbing (settle loop, `fresh` port, `snapshotSettleBackoffV1`).
- RT1f -> RT1g: the self-chain conflict was the `run-and-projection` file: stale base vs live (live added `process`/export cancellation control). Merged: stage's `root_command().paths()`, `action.clone()`/`action.call(..)` kept on live's new code. Other RM1j-chained files untouched.
Precheck (300 lines): OK for SR2j, GI1i, LB1d, WS1f, RT1g, TY2f, LR2a, BS1c, RM1j. Remaining reds are not mine (TG2, H461h chain, A1k, R8e, F3b7 ...).
Not proven by tsc/tests (no slot used). Note: `/Users/ueli/semio-wave-sp/1205/FX18/stage/stage.json` still lists `SR2i` in its own `after`; the queue line (LR2a,FX15) is what the train reads.
