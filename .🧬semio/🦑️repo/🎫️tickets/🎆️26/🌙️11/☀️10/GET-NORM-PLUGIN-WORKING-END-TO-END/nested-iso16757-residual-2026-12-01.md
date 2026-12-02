# ISO 16757 residual suite, 2026-12-01

The historical q3 workspace run at 05:30 failed six root tests, five live editor acceptance tests, two editor integration tests, and one mutations test. A later p1 run at 08:59 passed all 44 root library tests, including the fingerprint-gaming scan, cucumber kind coverage, editable leaf influence, schema validation and all four diff tests; it also passed all 22 mutation library tests, including the previously failing text demo. The p1 command exited zero. This demonstrates that those q3 failures were fixed in the later p1 source, but does not establish a current full-workspace pass.

The q3 editor live failures cited dotted collection lookup and `geometry.objects` as an insertable list. The current shared acceptance helper resolves dotted collection paths through `get_value_at_path`, and the current ISO viewport insert palette contains six list-backed catalogue collections and excludes the geometry object map. The two editor integration assertions had separate subsequent fixes documented in `vdi-remaining-scene-demo-2026-12-01.md` and `outliner-retained-dispatch-2026-11-30.md`. These editor fixes still require a current test run.

`repo test-file` accepts only JavaScript and TypeScript, not the Rust test file. A focused `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --offline --locked -p semio-s-artifact-norm-iso16757 --lib inferences_compliance_report` is running; output: `🗑️generated/codex-iso16757-targeted.log`. At the time of writing it was capturing a source snapshot and had no result. No ISO source was changed in this investigation.

The focused run completed source snapshot `sha256:848dfed81948` and remains in repository setup; no test result yet. Current `selected_rows` also recursively discovers nested arrays and keyed object rows, addressing the q3 touch-selection assumption in source; this is static inspection, not a passing test.

The focused run is now waiting in the shared capacity queue (`door.capacity`), with three requests ahead and insufficient memory; compilation and tests have not started.
