# Native companion suite selection

Run these from the repository root, sequentially, with one Cargo process at a time through the shared prototype ingress. Do not start them while the coordinated PDF compiler is active. The 2026-12-01 handoff explicitly requires the full reactor host, generic retirement, and full media-in suites; the two focused Job/replay routes below additionally cover the new pending-receiving path. No command was executed by this audit.

```sh
repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-tests-03-2 --lib --no-fail-fast
repo cargo --store=shared --configuration=prototype -- test -p semio-framework-job --lib native_pending_producer_returns_and_recovers_under_original_job_source
repo cargo --store=shared --configuration=prototype -- test -p semio-framework-job-receiving --test original-receiving-source cancelled_source_recovers_actual_pending_child_with_same_construction_issuer
repo cargo --store=shared --configuration=prototype -- test -p semio-os-store-replay-operation --lib pending_original_post_cancels_with_its_receiving_work
repo cargo --store=shared --configuration=prototype -- test -p semio-os-store-replay-operation --test operation-unit replay_retirement_forwards_both_pending_receiving_frontiers
repo cargo --store=shared --configuration=prototype -- test -p semio-framework-value-retirement --no-fail-fast
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml' -p semio-s-artifact-stdio-pdf-pdf17-media-in-tests --lib --no-fail-fast
```

## Manifest and target evidence

- Reactor: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪢️tests-03-2/📦️packages/🦀️rust/Cargo.toml`, lib target. Handoff requires all 53 tests, including `a_closing_instance_does_not_burn_the_drive_loops_opportunity_budget` and `original_guest_job_loan_retains_whole_value_error_and_actual_context`.
- Job producer: `🧰️framework/🔨️modules/🧵️job/📦️packages/🦀️rust/Cargo.toml`, lib target; its construction module mounts the named test under `🏭️construction/🧪️tests/🦀️.rs`.
- Job receiving: `🧰️framework/🔨️modules/🧵️job/🛬️receiving/📦️packages/🦀️rust/Cargo.toml` explicitly declares `original-receiving-source` at `🛬️receiving/🧪️tests/🦀️.rs`.
- Replay: `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔁️replay/🎮️operation/📦️packages/🦀️rust/Cargo.toml` mounts the native cancellation law in its lib and explicitly declares `operation-unit` for the forwarding law.
- Generic retirement: `🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/Cargo.toml` declares six integration targets (`original-selected-retirement`, `scalar-collection-grants`, `original-retirement-work`, `original-inline-retirement`, `retirement-lib-laws`, `controlled-retirement`); the package-wide command includes them and its lib.
- PDF media-in: PDF workspace above, package manifest `🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/🎞️media-in/📦️packages/🦀️rust/Cargo.toml`; full lib includes the thesis route. The PDF workspace is separate from the root workspace.

Results and logs belong under this ticket's `🗑️generated` directory. A test filter exit of zero is not evidence that a law ran: check Cargo's test count and preserve each selected package/target result.

## Updated exact manifests and native capture custody

The Job, Job receiving, Work contract, retirement, and replication packages are members of `🧰️framework/Cargo.toml`. Pass that manifest explicitly. The root manifest owns the OS replay and reactor packages. The PDF packages use their own manifest. Keep test execution inside the same repo Cargo call that built its harness. The verified native lane was retired by another cache command before direct reuse.

Additional focused cases:

- Framework Work contract, package `semio-framework-value-control-contract`, lib test `resident_receiving_committed_proof_keeps_only_its_original_source`.
- Framework replication, package `semio-framework-replication`, integration target `retained_diff_sequence`, test `retained_diff_sequence_matches_original_intermediate_sqlite_values_and_refusal`.
- Framework retained replication, package `semio-framework-replication-retained`, lib test `retained_row_patch_apply_preserves_portable_rows_and_every_cancelled_frontier`.
- OS DSL derive, package `semio-os-kernel-dsl-derive`, lib test `retained_dispatch_requires_each_leaf_and_parses_as_rust`.
