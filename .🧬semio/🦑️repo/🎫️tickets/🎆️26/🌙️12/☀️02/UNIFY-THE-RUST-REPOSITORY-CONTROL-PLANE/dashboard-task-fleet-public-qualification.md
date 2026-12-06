# Dashboard Task Start and Fleet Monitoring

A pending worker launch can no longer open its form after the user leaves Fleet to monitor Tasks. The original source opened a third window when discovery completed after the English Show Tasks action. The fix requires the original focused Fleet window and matching worker for deferred launch, clears the wait notice on dismissal, and prevents returning to Fleet from rearming the old request. Discovery and existing task execution continue independently. The renderer laws exercise unchanged focus, changing selection, cancelling discovery, visiting Tasks, and leaving then returning, in English and German.

| Evidence | Result |
| --- | --- |
| Independent Python CSV worker-intent oracle | 8/8 |
| Native terminal | 3/3 |
| Native renderer laws | 124 passed, 1 ignored |
| Maintained Fleet live detail, saved evidence and recovery, both languages | 1/1 |
| Maintained named worker keyboard launch, monitor and stop, both languages | 1/1 |

The independent portable-pty and vt100 driver launched a registered dashboard tool from its keyboard launcher using the installed public Repo. The tool ran a real test-owned Python child through repo tools exec --light, with the native handler recorded in the public profile. The driver verified a physical two-worker readiness census, published the second worker’s readiness while the task was running, returned to the exact running task, stopped it, and verified both the terminal receipt and updated Fleet view after reattaching. Standalone semantic commands, tasks, logs and daemon stop verified one registered command, one task, exit 130, one startup marker, no natural completion and independent process retirement. The fixture checks the physical cwd and literal whitespace, option-shaped Unicode and empty argv.

| Language | Submit to visible child output | Readiness 1/2 to 2/2 | Stop to visible terminal state |
| --- | ---: | ---: | ---: |
| English | 302 ms | 987 ms | 90 ms |
| German | 90 ms | 978 ms | 141 ms |

The timings are individual macOS ARM64 observations under ordinary 768 MiB qualification. The installed Repo and separately built standalone came from different source cuts. The fixture uses private, physically updated readiness records and actual local task lifecycle. Signed execution on an enrolled worker and Windows/Linux runtime were outside this qualification, and the standalone actor was run by a headless harness without invoking the interactive Repo dashboard command.

- Installed Repo SHA-256 02387166e41c7dddb04012f56254f4200e3f009f04446fcc41dbe74e902e9e96.
- Standalone dashboard SHA-256 2eb1279a6a2a5cae89277413f367bf33d357dff7f717d5b03f090843a64529cf.
- Independent public PTY driver SHA-256 6d5f3a5a52072ba8da11a2bd87375218497c53b29e899045df18e7ebaf154e26.
- Maintained PTY driver SHA-256 7a2ce5a260cb18360fe5703aa256dd6e49146cf066c9a403383ba0d33c4046b2.
- Exact product and test paths in [material witness](🗑️generated/routes/dashboard-focus-intent-materials.json).
- Raw evidence in [public task receipt](🗑️generated/routes/dashboard-public-task-fleet/p-1xv5tusu/result.json), [red renderer run](🗑️generated/dashboard-focus-red-law.log) and [green renderer run](🗑️generated/dashboard-focus-green.log).
- Reproduction uses verify-dashboard-task-fleet-public.py with the exact Repo and standalone paths and SHA-256 arguments, under ordinary capacity. The driver and neutral fixture are kept in the ticket.
