ready to land (precheck OK on the queued tree at 15:20): H447g, G1m, A1k, H461h, N4b3, TT1c, MM1a5, MM1e8, MM1c-a7, MM1c-b6, HR2b2g, HR2b4d, HR2g, JH2b7, MM1g-a6, MM1g-b5 (stages under /Users/ueli/semio-wave-sp/1205/RS53/<id>); tsc/tests not proven, see Proof

# RS53 (12/05): restage of the H447f chain, H461g, N4b2, and the MM1e chain

- H447f -> H447g: hand merge of the root `host-capacity/🟦️.ts` (live's `planFloor`/`floor` kept, stage's `{store,nowMs}` argument to `boundCargoRequestV1` kept). Other files rebased on live.
- G1l -> G1m: root (live's `planFloor` plus G1's `step`/`highWaterFloorV1` in one `floor`) and scheduler ticket (live's `await release()` plus G1's `lostRunnerErrorV1`). `after` H447f -> H447g.
- A1j -> A1k: root (live line plus A1's `runForecast`/`forecasted`).
- H461g -> H461h: both conflicts were in the storage-gate: (1) the tests file, where live already carries the same retry tests in its new `control` API: H461's older copies of those lines dropped, live's kept; H461's two new tests moved into the middle of the file so their hunk does not touch the end-of-file hunk of H445A0n's chain; (2) the gate root, where live added two imports at the same spot as H461's `describeGateV1` import: H461's import moved up two lines. FX16's id-generator fix is untouched.
- N4b2 -> N4b3: launcher (live's `recoverStorage` kept, stage's `reportLaneContinuationV1` kept) and the test-file run file (live's `CARGO_PREPARATION_CEILING_FACTOR_V1` kept, stage's verdict reader kept). TT1b -> TT1c (successor, same resolution on the same file).
- MM1a4 -> MM1a5: tree of `decision` and `admission` replaced by what the precheck's chain simulation makes of them on live (live's 10:38 and 12:30 changes baked in, nothing else). This is what lets MM1e chain on it: a hand resolution next to live's edit cannot merge against a simulation that lacks it. No other file of MM1a4 changed.
- MM1e7 -> MM1e8: `decision` and `admission` hand-merged on the MM1a5 trees (kept: `consumer`, `rawCredit`; live's `growsParent`, `recalculate`, `retry`, `megabytes`); root rebased on A1k with `consumer` added to the growth request. HOLD-RS53 lifted.
- Successors rebased on MM1e8's / JH2b7's new trees, ids bumped, `after` rewritten everywhere: MM1c-a6 -> MM1c-a7, MM1c-b5 -> MM1c-b6, HR2f -> HR2g, MM1g-b4 -> MM1g-b5, HR2b2f -> HR2b2g (its deletion of the interactive-reserve block in `decision` kept), HR2b4c -> HR2b4d, MM1g-a5 -> MM1g-a6, JH2b6 -> JH2b7 (root rebased onto A1k; live moved the scheduler inline tests into `scheduler/🧪️tests/⌨️command/🦀️.rs`, so the stage's one-word "job" edit now targets that file). MM1h1c (RS56) and MM1h2d print OK against the new trees.
- Not mine, seen failing earlier: H445A0n (now H445A0o), R8d, A1Rc, TD1c, RM1i.

## Proof
- Precheck with chain replay: OK for every stage above and for L5c, A2f, MM1h1c, MM1h2d.
- `repo stage chain MM1e8` (earlier tree): 27 stages applied, no conflict at H447g, H461h, G1m, A1k.
- Chain of MM1g-b5 and tsc on it: see the last line of this file.
- NOT proven by tsc/tests or a fresh `stage chain`: all four proof slots were held by other lanes for 30 min (15:00-15:24); my waiting chain run was cancelled and the overlays removed. Rerun `stage chain MM1g-b5 --queue queue.txt` then tsc on the chain files.
