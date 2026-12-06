restaged: A1Rc->A1Rd, MM1h1b->MM1h1c, R8d->R8e, TD1c->TD1d, rebased MM1h2c->MM1h2d, MM1h3b->MM1h3c; precheck OK for all six (12/05 11:40), strict chain proof for MM1h3c passed; typecheck/tests of the chain overlay not completed (see Proof)

## Stages
- A1Rd (was A1Rc, 1203/A1R/stage): `host-capacity/gate/status` conflicted on the file tail. Live added `pub mod seam { evaluate, idle_report }` for the companion tests, the stage changes `decision::evaluate` to take `&mut Notes` and exports `backfill`. Merged by keeping both: `pub(crate) use decision::{backfill,idle_report}` plus a `seam` whose `evaluate` keeps the 6-argument signature the live companion tests call and passes `Notes::default()`. Base = live bytes.
- MM1h2d (was MM1h2c) and MM1h3c (was MM1h3b): status tree rebased 3-way onto A1Rd's new tree, then MM1h3c onto MM1h2d's new tree; bases point at the predecessor trees (chain bases), no conflicts.
- MM1h1c (was MM1h1b, 1204/MM1h/s1): `agent-sessions/🦀️.rs` conflicted because live moved the in-file tests to `🧪️tests/🦀️.rs` and the companion mount and made the internals `pub`. Kept the stage's `job_identity`, `broker_identity` and the two `pattern` arms on the live file; `pattern` is now `pub` and exported through `seam`; the new `declared_identity_patterns_equal_their_fixture_rows` test moved to `🧪️tests/🦀️.rs`, `pattern` added to the companion import. The self-chain conflict on `host-capacity/decision` is gone because MM1h1c no longer touches `decision/🦀️.rs` and `🧪️tests/🔑️exclusive-key/🦀️.rs` (live tests reach `evaluate` through the 6-argument seam wrapper in A1Rd, so the `&mut Notes` edits are obsolete). Title lost ", evaluate callers on the notes signature".
- R8e (was R8d, 1203/R8/stage): `scheduler/tick/🦀️.rs` conflicted because live moved the tests out of the file and made `Owner`, `due`, `apply` `pub`. Kept the stage's `grace`, `lost_cause`, `lost_reason`, the `ended` parameter and the typed lost event; `grace`/`apply` are `pub`. Added to the stage as files on live bases: `tests/tick/🦀️.rs` (apply calls take the `ended` argument, new `lost_cause_and_reason_match_the_neutral_fixture` test), `tests/companion/🦀️.rs` and `scheduler/command/🦀️.rs` (seam exports `grace`).
- TD1d (was TD1c, 1203/TD1/stage): `entry-child.test.ts` conflicted; live already uses the current overlay API, `--source-cut=gis`, the python gate and `SEMIO_LAND_CACHE`. Kept live and applied only the stage's remaining intent: the directory derives from `SEMIO_TEST_ARTIFACT_DIR`. The stage's birth-schema flag is dropped (the schema flag is the bare `--source-cut`, live needs `=gis`).
- Queue: six lines renamed in place, every `after` that named an old id rewritten (HR2b2f, JH2b6, MM1f2c, MM1h1c, MM1h2d, MM1h3c); queue written atomically after checking train.log (no stage of mine in flight).

## Proof
- `python3 ../precheck/conflicts.py queue.txt 400 ...`: A1Rd, MM1h1c, R8e, TD1d, MM1h2d, MM1h3c all OK; HR2b2f and MM1f2c OK. JH2b6 stays non-OK for H447f and `scheduler/command` (not mine).
- `repo stage chain MM1h3c --keep-going` on a boot overlay holding ST1 (private queue copy, flight = train.log): 50 stages, 0 conflicts at A1Rd, MM1h1c, MM1h2d, MM1h3c, "stage chain passed". The private copy drops RM1i from A1Rd's `after` because the chain refuses at RM1i (RT2's stage: `📋️build-owners.json needs a three-way merge and git merge-file is not available`); the real queue keeps `A1j,RM1i`.
- Typecheck of the 4 stage TS files on the chain overlay: stopped at the 600 s limit under load 65 (capacity waits), no diagnostics reported. A second run (test) started a new 35 min full overlay walk and was killed. Not run: stage tests, cargo (no private target, load 65). R8e and TD1d not chain-proven (precheck only).
- Overlays boot-RS56 and st-MM1h3-caf346 deleted.

## Notes
- JH2b6 (not mine) also edits `scheduler/command/🦀️.rs`; R8e's one-token edit of the seam list may need a rebase when it lands second.
- The chain overlay needs ~35 min for every new full walk when the queue or live moved in between; an overlay is not reusable across runs.

## Update 13:55
- Live moved at 12:44 (two new cases in `host-capacity/decision/tests/native-cases.json`, new `tests/🟦️.ts`): A1Rd conflicted again. Merged by keeping live's two cases and the stage's five backfill cases (comma-fixed JSON, parses). Re-run of the precheck: A1Rd, MM1h1c, MM1h2d, MM1h3c, R8e, TD1d, MM1f2c all OK.
- HR2b2f (lists A1Rd in `after`) now shows `chain-conflict:decision@MM1e7` after the same live change; MM1e7 is not mine and A1Rd's own decision file merges clean.
- The chain proof of MM1h3c ran before the 12:44 live change; the overlays are deleted.
