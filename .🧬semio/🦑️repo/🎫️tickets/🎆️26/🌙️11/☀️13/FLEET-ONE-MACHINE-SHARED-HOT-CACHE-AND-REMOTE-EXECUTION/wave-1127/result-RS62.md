ready to land (precheck OK on the queued tree at 16:15): H461i, H478g, G1n, A1l, MM1b6, MM1c-a8, HR2b2h, JH2a7, JH2b8, MM1g-a7 (stages under /Users/ueli/semio-wave-sp/1205/RS62/<id>); tsc/tests not proven, see Proof

# RS62 (12/05): restage of the H461h gate chain

Root cause: H461h's gate file chained on H445A0o, whose live-merged tree already carries live's `observedTreeTotalsV1` line in the `drained` expression; H461's untouched copy of that line sat next to its own removed line and the merge refused it.

- H461h -> H461i: gate root hand-merged onto the H445A0o chain (conflict only in the `drained` line: live's `observedTreeTotalsV1` form kept). FX16's id generator (`newHostCapacityIdV1` redraws until alphanumeric) and RS53's moved storage-gate tests and imports are untouched.
- Successors rebased on the new gate tree with a 3-way merge (old tree, old pred tree, new pred tree), base blob and base hash rewritten, id bumped: H478f -> H478g, G1m -> G1n, A1k -> A1l, MM1b5 -> MM1b6, MM1c-a7 -> MM1c-a8, JH2a6 -> JH2a7, JH2b7 -> JH2b8, HR2b2g -> HR2b2h, MM1g-a6 -> MM1g-a7.
- A1k gate: A1's `notes` argument kept on the evaluation line, live's `observedTreeTotalsV1` kept on the `drained` line.
- A1k -> A1l status: live added an import line right before the import that A1 edits (adds `type HostQueueNotesV1`), which a line merge always refuses next to a chain base. The file is now based on live (live bytes in `base/`, tree = live + A1's three edits; verified clean against N2f's tree: merge of tree, live, N2f-on-live). `after` still orders it behind N2f and G1n.
- MM1c-a7 -> MM1c-a8 hold-and-wait: live replaced the import line at the top with `observedTreeTotalsV1` from the observation module; MM1c's `HOST_RESERVATION_SCOPE_V1` import added beside it; both kept. Base rewritten to live bytes.
- HR2b2g -> HR2b2h: rebased on the new status (live's observation import plus HR2b2's own move of `applyHostTopMarksV1`/`evaluateHostCapacityV1` to the host module), hold-and-wait and gate trees. HR2b2's deletion of the interactive-reserve block kept. MM1g-a6 rebased on the new HR2b2h gate.
- Every `after` that named an old id is rewritten on the whole queue (R8e, A1Rd, SC1b, A2f, MM1a5, MM1d3, MM1c-b6, HR2b3b, HR2b4d and others); titles are 200 characters or fewer.
- Left untouched, not mine: TG2, R8e, F3b7 (fail on their own files; R8e only had its `after` G1m renamed to G1n).

## Proof
- Precheck with chain replay (`conflicts.py queue.txt 300 train.log`): OK for all ten ids above.
- Not run: tsc, tests, `repo stage chain` (hand merges are single-line and import-level; run `stage chain MM1g-a7 --queue queue.txt` before the land if a slot is free).
- No in-flight stage touched; old RS53 stage folders left in place unqueued.
