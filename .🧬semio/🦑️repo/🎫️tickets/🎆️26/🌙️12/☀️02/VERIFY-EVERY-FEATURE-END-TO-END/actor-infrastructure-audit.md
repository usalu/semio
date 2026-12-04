# Actor Infrastructure Diagnostic Audit

The captured actor package no-emit check recorded twelve infrastructure diagnostics after the PendingEntry fix. This audit compares current declarations and call sites without starting Cargo or a new typecheck; it does not claim that all twelve diagnostics were rerun.

- SDK package acquisition still reads authority.original at acquisition/🟦️.ts:17, although NxPackageSourceHostV1.authority at line 11 exposes repositoryRoot, network and child only. The checkout comparison receives undefined at runtime, blocking this acquisition path.
- The nested scheduler branch at invocation/🗓️schedule/🟦️.ts:115 still constructs ScheduledContextV1 without its required reserveMegabytes. This affects nested managed invocations, including a possible FEM/CLI path; the downstream impact needs a targeted invocation test.
- The CLI revision runtime export exists at build/📥️inputs/🔏️revision/🟨️.mjs:105, but the adjacent 🟨️.d.mts still omits captureWorkspaceProjectRevisionV1. The recorded CLI error is a declaration mismatch, not a missing implementation.
- The sidecar still writes input.work.drainGate at build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts:1827 while the input.work declaration at line 1649 omits that field.
- The scheduler still accesses stale.dependencyReadmission at invocation/🗓️schedule/🟦️.ts:144; the captured type reported that field absent. Its current upstream type was not independently rechecked.

Exact original diagnostics are retained in 🗑️generated/actor-package-types-after.log while present. Narrow repro is the actor package script declared TypeScript inputs under strict no-emit, as described in actor-pending-entry-typecheck.md; no stronger claim about a new successful or failed run is made here.
