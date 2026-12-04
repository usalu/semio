# Repo Startup Repair

The run output module imported a missing tee helper. Added per-stream owned output copying sharing the tee byte limit; the tee tests passed (4 tests, 18 assertions). `SEMIO_LANGUAGE=en repo scheduler status` subsequently succeeded.

An independent concurrent image-recovery refactor had also left missing exports and a stale maintenance import. Implemented the recovery checks using the existing disk policy, updated moved imports, and verified current pressure and slack behavior (1 focused test, 6 assertions). Both tests ran with the managed Bun runtime and `--config /dev/null`, because `repo test-file` was waiting for unrelated edit health.

A later `repo tools exec --light bun -- --version` failed on another missing export, `pinnedGraphQueryV1`, in graph/current. Repo startup is therefore not verified globally.
