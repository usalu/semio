ready to land: /Users/ueli/semio-wave-sp/1201/H419/stage (gate check pending (train); land with --rebase; overlaps by region only with H406 / H384 / H411 / H417 stage-b on land/🔣️.json, 🧬️schema/🔣️.json, 📖️texts/🔣️.json and with H382s2 on 🧭️flow/🟦️.ts, so land it after them or let the rebase merge)

# H419 land survives live drift

## Measurement (land logs T/🗑️generated/*/land-*.txt)
- 25 logs end in "Refused to land"; 7 of them refuse for stale bases (13 "Stale base" lines in total), 4 of those with exactly one stale file and nothing else wrong (H403 r285c, H397, H400, and H380 h373b). 18 refusals are gate failures.
- In r285c every gate was green after about 12 minutes (suite-law alone 621 s); a one-line peer edit of 🌡️load/🧮️need/🟦️.ts landed in live during the gates and the late check under the lock refused the whole landing.
- Cause found in code: `repo land --rebase` rebased only once, at the start (and re-ran verify only after an admission WAIT). The check under the lock (`landBaseProblemsV1`) never rebased, so any drift between the start and the apply refused, even for a disjoint region.

## What changed (stage, 6 edited + 3 new files)
1. Bounded drift settlement (🧭️flow, 🔁️recheck, policy `rechecks.maximum`=3, schema, texts):
   - before taking the area locks the run asks `landDriftedV1` (a staged base moved, or a live input file of a gate has another digest than recorded);
   - if so it runs the existing verify again: three-way merge of the staged file onto the live one (`--rebase`), then the scoped recheck. Scope = live input changes UNION staged files whose merged content differs from what was gated (new `landChangedStagedV1`, snapshot now records the staged afters). Every other gate keeps its green verdict ("kept: no input changed");
   - a late edit between the last settle and the locks: under the lock the base check runs; with --rebase and rounds left the locks are released and the loop settles again (no gate runs while locks are held); otherwise the old refusal naming the file stands. Real conflict, no --rebase and exhausted rounds still refuse and apply nothing.
   - replaces the old "recheck after admission wait" (now the same path; the "earlier verdicts stand" line is still printed after a wait without drift). Removed text `progress.recheck`, added `drift.rechecking` (en/de).
2. Land claim held during the gates (🛎️claims `landClaimHoldV1`): the staged paths are claimed for the lane (note in en and de, ticket from SEMIO_TICKET_DIR) as soon as a `land` run starts; peers that check claims before editing (any machine, the claims folders are replicated) get the typed warning with holder, age and ticket. It is a warning, not a lock: nothing freezes, claims age out by themselves, paths another agent holds stay theirs, an unwritable claims folder never stops the landing. Ended as `fixed` on apply, `released` on refusal, failure or cancel.

## Tests
- New 🧪️tests/🌊️drift/🟦️.ts (9 tests): Python oracle (🐍️.py, fixture 🔣️.json, 6 rows) of the scoped recheck incl. staged deltas; fakes + injected clock for: disjoint peer edit merged and landed (typecheck re-run, round 1 only), peer edit of an unstaged input re-runs the gate without merge, unrelated edit runs once, same-lines conflict refused, no --rebase refused, bound reached refused (maximum 1, 2 gate runs), claim held with both languages and ended, claim ended on refusal, unwritable claims folder lands.
- Proven here, on a private clone proof folder (cp -c of the import closure of the touched files + the stage; removed): `bun test` of land/🧪️tests/🟦️.ts + 🛎️claims/🧪️tests + the new drift test: 77 pass, 0 fail (two existing wait/recheck tests needed no edit after the "earlier verdicts stand" line was kept). Stage-restricted `tsc --noEmit` over the 3 edited source files and the new test: no error in them (the proof clone lacks unrelated .mjs/.d.ts, whose errors are not about this stage).
- Never ran: `repo land check`, the full land gate, a real peer edit on another machine.

## Land order / coordination
- Land with `--rebase`. Region overlaps only: land/🔣️.json (H406, H398-stage: other keys), schema (H406, H384), texts (H406, H384, H417 stage-b), 🧭️flow (H382s2). If H382s2 lands first, the rebase merges flow cleanly (different functions); if it conflicts hand-merge: my edits are the `settle` closure, the lock loop, `holding`, and the `finally`.
- After it lands, r285-style refusals only remain for true conflicts or more than 3 drift rounds.
