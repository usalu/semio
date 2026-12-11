# Serve Snapshot Source

`serve start` now accepts and validates `--source=live|snapshot` and forwards it before `--`; arguments after `--` remain target arguments. Repeated conflicting sources are refused, as are invalid values and use with non-start commands. The schema and operation help describe the option.

The neutral JSON cases exercise both spellings through the command with a fake supervisor and AJV schema validation. The focused test failed before the change and passed afterwards. The full serve suite passed 19 tests, including detached ready/wait/stop, process cleanup and TCP readiness. No Play service or graph worker was started or stopped.

The public `repo serve start --source=invalid` still returned unknown option because it runs a sealed older implementation. The source documents `SEMIO_REPO_SEAL=promote repo test-file` as promotion-only, with no test run; promotion self-checks a candidate and changes the shared implementation pointer. Its cost was not measured, and it was not run. The fake-supervisor test provides a safe worktree preview of the produced `launch.json` command.

A ticket-local `serve-source.ts` invokes the real worktree serve handler through `repo tools exec --light bun -- <ticket>/serve-source.ts ...`. Its help succeeds, and an invalid source returns exit 2 from the updated handler before any launch. For a future snapshot launch, supply `start <target> --name=<distinct-id> --source=snapshot --wait-ready`; the handler creates its ordinary detached supervisor, which invokes the public `repo run`. This was not exercised with a real service; the public run implementation must itself support snapshot execution. The wrapper derives the workspace root from its current working directory.
