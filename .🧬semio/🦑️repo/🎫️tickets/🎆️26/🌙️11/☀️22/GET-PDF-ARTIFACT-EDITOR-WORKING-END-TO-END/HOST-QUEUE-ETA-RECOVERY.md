# Host Queue ETA Recovery

The missing queue ETA module is restored against the evaluator and localized catalogue. It reports a future ETA only for one active grant with a declared future end and enough observed or reserved memory. Multiple grants, ramp and queue estimates remain unknown; scheduler policy is unchanged.

The existing JSON fixture and SQLite oracle first failed because the module was missing. The focused test passed after restoration (1 test, 38 assertions) using repo tools exec --light bun -- test and the ETA test path. The host catalogue report rendering and named message tests passed, while its independent schema test fails because the existing Message schema rejects the existing light-lane reason. Combined run: 3 passed, 1 failed, 460 assertions. The initial repo test-file used a stale sealed snapshot without the module and failed to import it.

The Message schema now requires the existing light-lane reason in both languages. The evaluator emits it for admissions and Reason already enumerated it. Fixing that revealed three existing gate error messages (queueSessionFull, abandoned, inheritedIdentifier) also missing from the Message schema; all three are now explicitly required and typed. Unknown keys remain rejected. The ETA, catalogue and light-lane tests passed together using repo tools exec --light bun -- test (6 tests, 601 assertions).
