# Exact-Cut Release Lane Plan

The requested retained checkout exists and its `.snapshot.json` declares `9e2412b0a3dbd3a1f872f155a52e8462dd878b93dca5f00d6f9ea9091831b237`. Every command below names that root; require the driver to attest that digest and verify the resulting receipts. Run only after `wDmQt3i` completes and releases its lane and link authority. `components describe` writes semantic descriptors and publishes its selected model or browser facet; these are execution instructions, not read-only commands. No command in this plan was run.

## Measured capacity and cut

Read-only statvfs at planning time showed 29,215 MiB free on the host volume, 29,211 MiB on the Rust home image, and 23,350 MiB on separately mounted lane `p45fe11`. Lane `p4de98a` was on the home device, measured at 4,718,088,353 bytes and attributed to Structural; it may still be held, and the pool owns lane selection. Recheck all values after `wDmQt3i` and before each step; a prior 30,720 MiB free-lane request was refused even after growing `p45fe11` because only 25,917 MiB was available. Reacquisition does not promise a particular lane or reuse.

The completed `wsuzchV` release graph contains 1,192 units for Norm and Structural: 739 shared, 105 Norm-only and 348 Structural-only. A historical two-component admission needed 18,464 MiB (16,416 predicted plus 2,048 reserve). Historical Materials-only admission needed 7,068 MiB (5,020 predicted plus 2,048 reserve), but failed when a distinct writer had 2,946 MiB. These are different source generations and not current-size guarantees. Use one component per invocation to bound the selected cut, starting with 8 GiB minimum lane free (`8589934592` bytes), which is above the observed Materials admission. This is a minimum requested from the pool, not a bypass or a promise of sufficiency: the driver recomputes the actual batch and measures host and every writer; if it refuses, use the exact reported minimum on a fresh invocation only when that amount plus any other writer obligations fits. Do not ignore a refused forecast or treat host free space as lane free. The Energy release previously hit ENOSPC, so its independent pass must also satisfy the real gate.

Physical RAM is separate from disk. The historical Materials final was held at a 6,610 MB estimate plus a 2,458 MB host margin; descriptor emission was held at 4,096 MB plus the margin and requested growth above 4.5 GB. Leave competing heavy work settled and let the existing broker measure and admit each unit. A granted 8 GiB disk minimum does not fund these memory requests.

## Serial local growth and grouping

In the current driver, `components describe` uses `componentPassPlanV1`; it has no auxiliary jobs or stage dependencies. The three lean selections all share a workspace and therefore form one Cargo pass if grouped. With `SEMIO_OFFLOAD=never`, the idle-fleet reader returns null and the fleet plan has zero remote slots. Given a verified positive parent grant and one granted local token, `serialFinalUnitGrowthV1` selects the broker growth fallback for either a grouped lean pass or a single-component pass even though describe does not explicitly provide `serialCompilerGrowth`. These are conditional eligibility facts, not a promise the growth grant will be available. A grouped three-component storage forecast has not been measured, so the lower-risk plan below uses individual selections. Keep Norm Energy separate: including it with lean Norm components changes the common release profile to thin LTO.

## Commands

The ticket wrapper issues the ordinary Original Script envelope and retained capacity grant. The `SEMIO_COMPILER_PARALLELISM=1` setting requests the single-token topology; confirm actual admission in the logs. Each loop exits on the first failure. Do not run these loops concurrently. Preserve logs under the ticket generated folder through the normal owner.

```sh
selected_snapshot=/Users/ueli/Documents/semio/.cache/s/9e2412b0a3db
norm_ticket=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END
component_script=./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📜️script.ts
for component in norm norm-eurocode norm-eurocode-materials norm-energy; do
  NATIVE_EXEC_TARGET=workspace:components SEMIO_BUILD_MODE=release SEMIO_OFFLOAD=never SEMIO_COMPILER_PARALLELISM=1 repo "$norm_ticket/native-exec.ts" /Users/ueli/Documents/semio "$component_script" components describe "$component" --profile release --facet browser --snapshot-root "$selected_snapshot" --minimum-lane-free 8589934592 || break
done
```

After all four browser publications and Structural succeed and have exact-cut receipts, run the five prototype model descriptions serially with the same 8 GiB initial floor. Their own actual forecast is authoritative; prior five-component prototype admission demanded 30 GiB and was refused, so no successful single-component prototype forecast is asserted.

```sh
for component in norm norm-eurocode norm-eurocode-structural norm-eurocode-materials norm-energy; do
  NATIVE_EXEC_TARGET=workspace:components SEMIO_BUILD_MODE=prototype SEMIO_OFFLOAD=never SEMIO_COMPILER_PARALLELISM=1 repo "$norm_ticket/native-exec.ts" /Users/ueli/Documents/semio "$component_script" components describe "$component" --profile prototype --facet model --snapshot-root "$selected_snapshot" --minimum-lane-free 8589934592 || break
done
```

Verify each invocation’s completed publication and source proof, then use `components profile-independence` for the five named components against the same snapshot. A staged guest or source graph is not a successful receipt. Automatic policy-managed storage reclamation may run inside the driver; this plan performs no manual cache deletion and should not be executed if such reclamation is prohibited for the run.
