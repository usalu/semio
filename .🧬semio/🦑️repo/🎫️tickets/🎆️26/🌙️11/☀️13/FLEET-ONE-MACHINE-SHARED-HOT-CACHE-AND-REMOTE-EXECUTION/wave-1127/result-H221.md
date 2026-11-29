VERDICT: derive crate GREEN (compiled, with the H184 call site); consumer check not completed twice (host stalls, unrelated); no H184 error seen

# H221: backstop of the landed SP/H184/stage-A (live tree, 11/29 06:15-07:11)

## Commands (cwd repo root, foreground, one cargo at a time)
1. `repo cargo --store=shared --configuration=prototype -- check -p semio-os-kernel-dsl-derive-expand` -> exit 0 at 06:23 (3 min 30 s).
   Decisive lines: `units: 185 in total, 8 local hits, 0 fetched from the fleet, 177 compiled here`; `warning: semio-os-kernel-dsl-derive-expand (lib) generated 2 warnings`; `Finished prototype profile`. The crate was freshly compiled (warnings printed), so the real `expand_mutations` call site compiled. The 2 warnings: unused import (lib `🦀️.rs` line 10, a long `mutation_authority_*` import list) and unnecessary qualification `syn::Type` at `🔁️mutations-expansion/🦀️.rs:533`. Neither is in the H184 functions (not attributed to H184; the unused import is worth a look by whoever owns that list).
2. `... check -p semio-s-artifact-flow-mutations` -> `Internal error: Unknown current repository Cargo package` (the name in the brief does not exist). Real consumer chosen: `semio-framework-artifact-flow-flow-mutation-laws` (lib path `flow/vcs/🦀️.rs` includes `🧬️schema/🧬️mutations/🦀️.rs` which has `derive(dsl::Mutations)`).
3. `... check -p semio-framework-artifact-flow-flow-mutation-laws --lib` run 1 (06:24-06:42): exit 101. Run 2 (retry after 10 min, 06:55-07:11): exit 101. No `error[E...]` and no `retire_cold` text in either log. Every error is `could not compile <dep>` after `[unit-cache] stalled: the compiler of <crate> made no CPU progress for 300 s ... was killed` (run 1: value-clone-source, native-outcome, shared-issuance, clone-source-lease, call; run 2: job-publication, job-worker-authority, os-io, presence-native-snapshot), with the host warden at level danger (7.2 GB available). Infra/load, not H184.

## Not proven
The consumer with the derive attribute expansion (the flow mutations file) was never reached to completion, so the derive law running over a real aggregate under cargo is not confirmed beyond the H217 scan (551 aggregates, 0 refused). Logs: W/🗑️generated/H221/{derive,consumer,consumer2}.log (delete at the end of the wave).
Rollback id if ever needed: stage-A-20261129T051335-855deb (W/result-H210.md). Nothing changed in the live tree.
