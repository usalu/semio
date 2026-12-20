# Fleet Hosts Status Lease Import

The installed hosts status command exited 1 before loading its handler because the live TypeScript lease timeout imported `leaseTimeoutHolderOfV1`, which the order owner did not export. The verified retained `64f337d0c2b9`, `1250c518dfb1` and `cced550615ed` sources use the existing registry-backed `leaseHolderOfV1` capability. The extra database-path argument and the corresponding `blockerVia` projection had no implemented registry or formatter contract.

`🔒️leases/🟦️.ts::ResourceLeaseTimeoutErrorV1` now calls the existing registry holder read with the same resolved directory, resource and conflicting mode used by lease registration. It still captures holder evidence during a finite timeout and caches a missing result. A nonblocking miss only reads the registry when a consumer asks for its holder or localized text. The existing diagnostic continues to project observed PID, command, age, progress and same-process task evidence. Registry, SQLite lease ownership, service configuration and live leases were not changed.

## Evidence

- Installed `repo --language=en fleet status --section=hosts --json` reproduced the missing export, then exited 0 and returned valid JSON with `version`, `atMs`, `workers`, `totals` and `sources` after the fix. The corresponding focused Bun red run was `20261220T155858867Z-7095-qkhk4z`.
- Repo Bun run `20261220T160011622Z-8506-izewkb` passed 85 tests and 3,213 assertions. It exercises private leases across two real processes in all declared lease classes, both language renderings, and the new local-holder case with relative directory and post-release inspection. The existing neutral policy, cycle and progress fixtures also run their Ajv, SQLite and independent Python oracles.
- The unfiltered run `20261220T155921519Z-7376-pdnkwz` found a separate prior failure in the global timeout-construction census. The inactive cache reset path still throws a generic lease-shaped error when its producer exclusion reports busy. That existing reset was left outside this startup repair. The focused run filters only that census assertion.
