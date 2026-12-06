ready to land: TC1i, G1f, TD1b, RT1d (precheck OK for all four)

# RS32 restage (12/05)

## TC1h -> TC1i
- Conflict was `scheduler/tests/heartbeat` test. Live already carries the stage's whole change there (`transact<T>`, `class:"compile" as const`), plus its own tmpdir/lock-progress rewrite. 3-way merge preferring live equals live byte for byte, so the file was dropped from the stage (tree file, base entry and base blob). 33 files remain. `after` unchanged (LP1b); LR1b, H445A0i, A2e `after` renamed TC1h -> TC1i.

## G1e -> G1f
- Conflict was `scheduler/ticket`. Live gained `SchedulerTransactOptionsV1`/optimistic `look(progress)` and moved `sent` out of the beat loop. Rebuilt as live plus the stage's intent only: `schedulerLostTextV1` import, exported `lostRunnerErrorV1(reason)`, the `gone` finished-row lookup in `look` that gives the unknown result its `reason`, and the three `error.lost` throws (heartbeat unknown, complete not accepted via a fresh `look()`, runner row gone) now typed with the cause. The reserve-megabytes `error.lost` stays. A1d, R8c, SC1b `after` renamed G1e -> G1f.

## TD1 -> TD1b
- Conflict was `entry-child.test.ts`: live switched the scratch dir to `tmpdir()`, the stage to `SEMIO_TEST_ARTIFACT_DIR`. Merged as `process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()` (both intents, same rule as the stage's drift test), plus `mkdirSync`, the birth-schema `sourceCutFlag` argv and the current overlay API from the stage.

## RT1c -> RT1d
- Two `no-base` files (`cli/tests/entrypoint` test, `cli/schema/entrypoint` json), bases unrecoverable. Rebuilt on live bytes: test query adds `WHEN 'routes' THEN 'routes'` and `routes` keeps its arguments; schema kind enum adds `"routes"` after `"dashboard"` (live's new `"stage"` kept). New bases are the live bytes. Other 18 files untouched (chain on RM1g/SR2e, or clean).

## Proof
- Overlay `~/.l/3f08/boot-RS32` (APFS clone of boot-CL3, `node_modules/@semio-tech` links retargeted into itself so no write reached live; realpath checked before every copy), nice 15, transpiler cache off, direct bun, `ulimit -n 10240` (bun test with a directory filter hits EMFILE; pass file paths).
- G1: lost-cause 5 pass, silent-alive 5 pass, owner-liveness 3 pass (needed H445A0's `language/wait` and H478's `lanes/gate-wiring` tree files in the overlay: chain predecessors of G1).
- TD1: entry-child 1 pass (3 expects). RT1: entrypoint oracle 2 pass (336 expects) with the stage fixture 3-way merged onto live (stage tree alone lacks live's `stage` verb, the land merges it).
- Stage-restricted tsc over the 30 stage ts files: 18 errors, none in lines I merged. All come from the overlay lacking the chain predecessors and a stale CL3 snapshot (missing `SchedulerTransactOptionsV1` in the store, `grow-or-wait/gates`, `kind-predict`, `owner`, the unlanded `machine` progress field, duplicate `decideLaneAdmissionV1` from mixing H478 and G1 trees). Not a clean typecheck proof; the land gate proves the stacked result. Rust not touched, not run.
- Queue lines edited atomically; none of the four on a START without END (last flights B210917/B004626 ended).
