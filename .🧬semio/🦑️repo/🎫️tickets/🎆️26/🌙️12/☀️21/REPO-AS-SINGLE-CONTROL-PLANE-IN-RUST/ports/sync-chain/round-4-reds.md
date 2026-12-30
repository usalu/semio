# Round 4: every red test and its cause

End of the run: 23 Dec, 16:31. 912 passed, 24 failed, 16 ignored; the programs `0-first-engine` and `replica-engine-scenarios-1`/`-2` play the same engine tests, so the 24 are **17 different tests**. The real repository was unchanged at the end; the comparison for the first part of the run (engine first, sync off, daemon half 1) is missing, because the run was interrupted once. Those parts ran in the sandbox.

State of every repair below: **written, not compiled, not run.** Round 5 compiles and proves them.

## Real faults of the product (4)

| Test | Fault | What a user would have lost | Repair |
|---|---|---|---|
| `a_publisher_that_stops_after_any_part…` | a stop between the journal lines and the head: at the next start the lines beyond the head counted as published | the change: it stayed on this machine and was never sent, without a question | r3-14-1; r3-14-4 stops at every single write step |
| `a_kill_at_any_mutation…` | an error inside a change set was swallowed | nothing; the error was invisible | r3-14-2 |
| `resync_takes_the_named_files…` | a symbolic link was compared by the content of the file behind it | the text of a replaced link was not kept in `lost/` | r4-8 |
| `every_message_of_a_family…` | after a resync the question showed the text for returned files | nothing; the person answers a question that is described wrongly | r4-7, r5-4 |

## Old expectations (2)

| Test | Old | New, from the law |
|---|---|---|
| `an_unpublished_edit_survives…` (operator order) | the differing file is replaced | the edit stays with one open question (R1, R5); only `--take-shared <path>` replaces. r4-4 |
| `the_drift_audit_looks_at…` | b gets the fleet version back | b keeps its ordinary edit (R1). r4-4 |

## Faults of a test or its data (10)

| Test | Cause | Repair |
|---|---|---|
| `every_scenario_reaches…` | the table counted one deletion too few when a file becomes a folder; Rust was right, TypeScript also miscounted | ts-file-became-folder |
| `a_set_behind_an_asked_set…` | round 3 wrote the same text again, so no set arose | r4-4 |
| `case_e_a_round_checks…` | paths without a head do not reach the limit | r3-14-3 |
| `what_a_walk_finds_changed…` | the files carry exactly the present time, so the engine must look at them again; the test took "looked at again" for "sent again" | r5-3: the clock moves on; the last lines still count that nothing is sent twice |
| `every_case_of_the_shared_table…` (quiet) | negative clock values, which the schema forbids | r4-5 |
| `a_daemon_started_after_hours_off…` | `machine.json` without a key, so the place gate holds | r4-5 |
| `only_the_ports_that_were_handed_in…` | expected an older wording | r4-6 |
| `the_activity_record_exists_before…` | a machine that cannot prove its place writes nothing into the store, by design | r4-6 |
| `keep_local_publishes…`, `a_machine_with_many_open_questions…` | join and daemon used two machine ids | r4-8 |

## Not explained yet (1)

`the_python_reference_model_agrees`: the model and the table disagree about "two machines that publish the same path one after the other" (machine b). Either the model or the expectation is out of date; agent a228 decides it from `law-answered/rule-2.md`.

## What this run did NOT show

- **Scenarios 14 to 43 of `🌐️scenarios.json` and the tables traces, follow-budget and lineage were not played in Rust**: the test stopped at the first failure (index 13 of 44). r5-3 plays all and lists every failure, so round 5 may show new reds there. Scenario 18 (a path below a link) needs r4-9.
- Other tests that loop over a table stop at their first failure as well; their later rows are unproven until they are green.
- 16 ignored tests did not run, among them the real pinned build.
- TypeScript is separate: its open reds are listed in `red-typescript.md` and by the agents.

## Real faults found beside the run

| Fault | Loss | Repair |
|---|---|---|
| TypeScript daemon and emergency cleanup: a journal line beyond the head counted as proof that a copy in `lost/` was published | the only copy of bytes that were never published could be deleted | ts-shown-lines (applies to live on its own) |
| TypeScript: an open question kept the resync marker forever | the machine published nothing more | ts-fault-rebaseline-waits, -2 |
