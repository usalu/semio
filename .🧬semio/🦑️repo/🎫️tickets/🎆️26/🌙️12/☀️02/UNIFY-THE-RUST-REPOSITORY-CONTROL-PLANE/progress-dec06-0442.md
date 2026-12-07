# Control plane progress · 6 December, 04:42 CET

The public Rust Linux binary verified an installed Go tool in English and German. Both invocations exited 0. After modifying the installed fixture, both repeat invocations exited 1. This is the same binary that passed 16 public Linux inventory invocations. The 4,864 MiB host reservation waited 449 seconds before admission. Public cancellation while queued was verified separately. These results cover Linux ARM64.

The official workspace cleanup finished with exit 0 after correcting ticket ownership. The generic cleaner had counted ignored authored files in ticket folders as disposable. Open tickets now bypass generated-output discovery. The maintained cleanup suites passed 216 tests. Free space was 2,267,996,160 bytes before and 5,334,614,016 bytes after the live run. Other jobs shared the disk, so this difference is not an attribution of deleted bytes.

On macOS the CLI library passed 94 tests. A frozen resident Inputs binary now decodes the selected input once. Focused tests passed. The public English and German comparison and cancellation checks on this binary are outstanding. The standalone dashboard still needs its independently driven terminal journey. A named fleet dispatch reached a CAS service error during preparation. Local native work continued. Reporting the precise failure and demonstrating a successful dispatch are separate milestones. Native Windows qualification is outstanding.

All four coordinator and execution slots are assigned. Three Sol agents own dashboard, resident input handling, and worker error reporting. Terra agents completed independent audits. At the sample, the 16 GiB host reported 10 running jobs, four waiting, normal pressure, 6,757 MiB available and 2,371 MiB swap in use. Host-wide jobs include other work. CPU utilization was not sampled. Forcing additional compilers into this queue could increase wall time.

The next checkpoints are the resident binary comparison and the focused worker typecheck. Estimate tens of minutes after admission based on prior English and German runs of roughly 39–66 seconds each plus repeated comparisons and build time. The dashboard journey depends on linking its full dependency graph. There is no defensible finish time for the entire objective until Windows execution, the fleet data path, and removal of remaining runtime dependencies have evidence.

## Changes that shorten future work

1. Reuse one immutable executable per source and dependency digest across CLI, MCP, and terminal tests. Record the digest, target, build flags, and command with each result so retries only repeat missing checks.
2. Use the same language-neutral command fixtures across entry points. Assert exit status, bytes, cancellation, and progress. This would have caught the distinction between a command waiting for capacity and a command actually verifying an installed tool.
3. Separate queue time, compile time, startup, first dashboard paint, and command execution in timing reports. Compare revisions on the same host against the same inputs. This keeps a 449-second queue delay out of the startup budget.
4. Have the scheduler report the service and phase that failed with a typed retry reason. Keep local execution usable when shared storage fails. Budget parallelism by measured memory, and share compilation artifacts across verification jobs.
5. Give one module authority over ticket output retention. Check file identity and ownership before deleting anything. Exercise the same retention policy in every implementation.
