ready to land: N3e (was N3d, queue line in place, after LP1b) and SA1g (was SA1f, after ...,N3e); the stack-on stage for red 2 is not needed (a peer fixed it on live)

# FX8 (12/05): the two operations-test reds

Proof: one `cp -cR` overlay (`~/.l/3f08/boot-FX8`), product dir synced from live, each N3d tree file 3-way merged onto live, direct bun `--timeout 120000`, pinned `SEMIO_TEST_PYTHON_BINARY`, nice 15, transpiler cache off. Deleted afterwards. No live file touched.

## Red 1 (the --source flag / N3d): the stage's help fixture was stale, N3d's code was fine
- Cause: N3d's help snapshot was frozen onto a live state that no longer exists. It carried the in-flight TY1e wording (typecheck `--root`) that is not on live and not queued, and lacked live's newer lines (`cargo, stage` used-by, `build-routes, missing-target` in `--commands`). The verbatim tree overlay also reverted newer live catalog edits, which produced the extra "latency help" red.
- Fix in N3e: the help fixture is live + only N3d's intent (the `check` command, `--strict ... check`, `--json` used-by, examples, section). Hand-resolved 4 conflict blocks; TY1e wording is dropped (belongs to TY1e). Base is the live sha, `bases` updated, id bumped N3d -> N3e. SA1f's help rebased onto the new N3e tree (merge, no conflict), id SA1f -> SA1g. `after` columns rewritten in the queue (SA1g, MM1a3, MM2b2, JH2a4, MM1g-b2).
- Before: N3d tree verbatim on live: 2 fail (help snapshot, latency help), 19 pass. After: 21 pass, 0 fail.
- Typecheck of the operations test and file-check entry/test files: 0 errors.

## Red 2 (stage lock / cargo list): already green on live
- Cause was live's help snapshot missing `, stage` in the used-by lists of `--configuration` and `--store` (the stage command now reads them). Reproduced red on live at 04:55 (1 fail, 19 pass); minutes later live carried the fixture fix from a peer (`cargo, stage` present) and the file is 21 pass, 0 fail on live. No stage needed; N3e keeps live's lines.

Precheck: N3e, SA1g, MM1a3, MM2b2, JH2a4, MM1g-b2 print OK (other queued stages CL2, H447e, H461f, D1 report conflicts of their own, not mine).
