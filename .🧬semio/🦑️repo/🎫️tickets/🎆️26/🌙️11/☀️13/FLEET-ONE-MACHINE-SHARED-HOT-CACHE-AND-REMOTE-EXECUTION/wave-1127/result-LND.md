not ready: lane LND is a standing lander partner, no single stage (restaged copies under /Users/ueli/semio-wave-sp/1203/LND/<ID>)

# LND landing train partner (wave 1203, 12/03)

Runner pid 9717 alive (runq.pid). Train idle since 08:29 (log clock): every queue entry waited on ids that never landed (H440e, H481b, H464c, H448a5, H479b, H467c, H413e). All refused ids re-queued behind U1,U3.

| ID | stage queued | class | cause / fix |
|---|---|---|---|
| L7 (L7b) | 1201/L7/stage | live-red + flaky | build suite-law queries unrouted (U1); dev/birth wasm module instanceof test flaky (no relation to staged files); kept L7b after H413e,U1,U3 |
| H413e | 1201/R5/H413d | live-red | inputs test (fails on live too in L12 run); queries route needs U1 |
| H448a5 | 1201/R2/H448a5 | live-red | typecheck TS2307 in taxonomy-lanes (missing tests/rust-warnings path, fixed by L7b) + suite-law; now after L7b |
| H464c | 1201/R2/H464c | live-red | suite-law only |
| H481b | 1201/R1/H481b | live-red/load | 9 TS errors in untouched mode/profile tests, cargo timing tests under load 60 |
| H440e | 1201/R6/H440 | live-red | genuine-birth harness test + suite-law |
| H388f3 | 1201/H475/H388f3 | gate bug (U5) | group 1 0 failing crates, then rust FAILED; after U5 |
| H388f4 | 1201/H475/H388f4 | infra | rust passed, Stale base after 27 min gate (live changed reactor cleanup-pumps rs); rebase retry |
| H388f1b | 1201/H475/H388f1 | live bug | cargo: "Bounded physical Source revision required" at build/graph/generations .mjs in overlay; U5/live |
| H467c | LND/H467c | stage-caused FIXED | hub provenance test pinned materializer arity 4, stage adds `resume?` (5); test updated; platforms/build suite-law = live-red |
| H479b | 1201/R3/H479b | live-red/load | typecheck test-file errors + timing cargo tests (flip-flop "green on live" = baseline timing) |
| L4 | LND/L4 | stage-caused FIXED | TS2538 play playscopes test `targets[fixture.dev]` possibly undefined; narrowed |
| L6 | 1201/L6/stage | infra + live-red | CAS 507 for tests, suite-law (U1) |
| L9 | LND/L9 | stage-caused FIXED | stage.json title 214 chars > 200; shortened to 190 |
| L2 | LND/L2 | stage-caused FIXED | rebase conflict on observation .mjs/.d.mts and script-inputs .mjs; three-way merged against current live (git merge-file clean, node --check ok) |
| L12 | LND/L12 | stage-caused FIXED | TS declaration gaps: project-farm `relieve?` option and storage `relieveBuildGraphOptionalQuotaV1` not declared in .d.mts; added |
| L13 | LND/L13 | stage-caused FIXED | help snapshot fixture lacked stage/stage test/stage typecheck rows (+ --json used-by list); regenerated with live renderBuildHelpV1 from merged catalog; also rebased door/catalog/schema onto live |
| H488 | 1201/H488/stage | live-red | unit-cache complete/pool/cross-root tests fail on live too (reproduced complete test on live), suite-law |

Helpers: /Users/ueli/semio-wave-sp/1203/LND/{rebase.py,stagectl.py,snap.ts}. Queue lines appended with after-ids U1,U3 (H388f3 also U5, H448a5 also L7b). If U1/U3/U5 land under other ids the after columns must be re-pointed.

## Log
- 14:18 queue 34 lines, runner 9717 alive, train.log last line 08:29 (idle). U1/U3 not yet queued, so nothing starts; entries start the moment `END U1 rc=0` and `END U3 rc=0` appear in train.log.

## Handover
- This lane could not run the sleep-110 watch loop (foreground sleep is blocked for sub-agents), so the next lander must: (1) check `tail T/🗑️generated/H403/train.log`; (2) when U1/U3 are queued, verify their ids are exactly `U1` and `U3` (else sed the after columns); (3) after U5 reports, drop `,U5` from H388f3 (or if U5 never lands) and drop `,L7b` only if L7b is refused for good; (4) on each refusal read land-<ID>.txt, skipping `[script]` lines, and classify with the table above; (5) restage with LND/rebase.py (three-way merge of stage tree against live, bases hashed in stage/base/<hash>) and stagectl.py (add a live file to a stage).
- Known risks: L13 snapshot was generated, not run in a test overlay; L12 d.mts additions and L4 narrowing are unproven by tsc (train typecheck gate proves them); H467c arity test fix unproven.
