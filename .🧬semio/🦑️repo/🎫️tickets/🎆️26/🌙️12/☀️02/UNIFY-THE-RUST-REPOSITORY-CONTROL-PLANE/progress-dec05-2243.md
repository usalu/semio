# Rust control plane progress · 22:43 CET, 5 December

## Verified since the 22:01 checkpoint

On macOS, both English and German public `repo capacity run --memory=64 --cpu=1 -- <repo> --version` now run through a Rust supervisor, Rust scheduler and physical capacity grant on an initialized store. On the same machine, alternating frozen executable versions gave these end-to-end timings. Each median includes three warm invocations.

| Language | Prior median | Rust median | Rust observed range |
|---|---:|---:|---:|
| English | 553 ms | 161 ms | 158–180 ms |
| German | 718 ms | 189 ms | 171–720 ms |

The ranges matter when judging interactivity. This measures a scheduled command. Dashboard first frame and task start are separate measurements. [Public timings](🗑️generated/routes/capacity-native-supervisor-benchmark.json)

An independent public test saw child stdout and stderr before exit, the real run record finishing with the child's exit code 7, and cancellation returning 130 after removing the child and its descendant. Two concurrent distinct jobs shared the same store across the existing and new supervisors. Separate same-job tests recorded one child for an owner and watcher. A nested Rust invocation verified the enclosing job, process ancestry and physical grant. Wrong grant IDs and oversized requests failed before child launch. [Independent supervisor proof](native-capacity-supervisor-public-proof.md)

## Problems found and fixed

The scheduler had been accepting malformed complete journal rows and could discard valid later work during repair. Native and retained writers now preserve evidence on malformed complete rows and can recover an unfinished tail. A sleeping heartbeat could add roughly 400 ms after job completion. Completion now wakes it. The scheduler key now uses the full command-and-directory digest. [Journal and single-flight qualification](scheduler-journal-and-single-flight.md)

On Linux, ticket-owner verification could compare kernel start ticks with the process start date published by the scheduler. The fix separates the kernel lock identity from the public ticket birth format. All 15 scheduler tests passed locally after the change. A real Linux guest is being qualified. The native disk reader is also being wired into nested admission. Recent build and schema validation passed on the Mac.

## Next milestones and timing

The next public milestone is a policy-sized scheduled command with no explicit memory flag, including a run against learned history, followed by cancellation and a check that all grants retire. The separate disk milestone is a physical-volume wait, recovery and cancellation through a public invocation. Budget 20–60 minutes from an admitted warm build for the next public results. This is an engineering estimate, conditional on disk headroom and agreement with the independent fixtures.

The full cutover still needs route-by-route verification, coordinated activation of existing stores, human task launch and fleet monitoring qualification, and matching runtime evidence on Linux, Windows and the devcontainer. The last inventory found 34 build families and 38 domain roots, with overlaps. A completion percentage or release date would overstate what has been measured. [Public command inventory](public-command-migration-denominator.md)

## Resource use

All four local agent slots are working on integration, policy and learned estimates, physical disk admission, and independent Linux verification. At 22:40 the host had 10 logical CPUs, 16 GiB RAM, one-minute load 6.72, and 2,061 MiB disk free. Load average alone cannot establish utilization of every core, and total RAM cannot establish current memory use. Warm targets are shared. Old ticket artifacts have been reclaimed while keeping evidence for previous releases. Parallel full links compete for disk and are subject to the managed admission floor. Actual Windows execution still needs an eligible worker.

## Development speed for future agents

1. Generate a coverage table from the public registry. Record the implementation invoked, source digest, platform and last public proof for every command. Agents could select the next uncovered operation without repeating discovery.
2. Build each source digest once per target and profile. Lease the resulting binary to independent verification jobs, then reclaim it when its last consumer exits. Publish artifact size and reclaimable space in capacity status.
3. Share language-neutral fixtures across Rust, the independent reference and the public executable. Include corrupt records, interruption, retries, mixed-version writers and real child cleanup. This catches protocol errors that successful CLI exits miss.
4. Publish separate distributions for executable startup, dashboard first frame, input-to-render, queue wait and child launch. Bind each timing to a binary digest and execution route so a silent runtime fallback is visible.
5. Keep one eligible runtime worker per supported platform. Make queue reason, execution phase and cancellation observable through the same repo operation humans and agents use.

The ticket remains open. The latest supervisor proof uses a frozen executable and live workspace sources. A sealed, same-source release across targets is still pending.

## Verification after the resource sample

The next macOS binary, SHA-256 beginning `9f3a8d3f6caa`, passed ten public capacity observations, the bilingual nested-grant matrix, and all four independent supervisor cases after the process-identity and disk-admission changes. A small real Linux guest ran the authored queue module. Its process-start query returned no identity and the independent system query also failed there. A Linux runner with the required process observation capability is still needed for the positive case. The learned-estimate reference suite has passed 12 cases. Its public command proof is underway. [Nested observations](🗑️generated/routes/disk-birth-nested.json) · [Supervisor observations](🗑️generated/routes/disk-birth-supervisor.json)
