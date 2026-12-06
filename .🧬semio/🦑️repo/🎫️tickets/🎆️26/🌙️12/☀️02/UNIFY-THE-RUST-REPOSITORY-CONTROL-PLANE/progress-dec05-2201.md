# Control plane progress · 5 December, 22:01 CET

## Delivered and measured

On macOS the ordinary capacity command can start, cancel and nest real work under Rust admission on an initialized native ledger. It preserves the child’s arguments, working directory and exit code. The English and German nested tests passed again against the newly linked executable. The scoped TypeScript check and standalone Rust schema tests passed. [Public command evidence](public-native-capacity-execution.md)

The previous Rust path repeatedly compiled schema definitions irrelevant to the request. The build now derives four smaller validators from the canonical schema, following transitive references. Three alternating warm observations per language put the median public command time at 738 ms in English, down from 1,273 ms, and 791 ms in German, down from 1,294 ms. These are end-to-end timings for admitting and launching a version command through the scheduler on a loaded Mac. One English observation still reached 1,273 ms. They do not measure cold binary startup. Independent Ajv validation agreed on 188 of 188 full-schema versus projected-schema cases. The old binary lacked equivalent phase timings, so the measurements cannot attribute the entire improvement to validation. [Independent oracle](verify-capacity-schema-ajv.mjs) [Paired measurement procedure](benchmark-capacity-selected-schema.py)

Earlier human-dashboard measurements put the first fleet view at 84–91 ms for 384 workers on the tested revision. The same evidence does not establish the latency of starting a task or of every dashboard interaction. [Dashboard checks](dashboard-5aadd-keyboard-qualification.md)

## Work underway and timing

The next checkpoint is a real child admitted with policy-calculated resources and no explicit memory flag. The independent reference already covers fixed memory, fewer jobs than requested, and a reduced memory booking. Allow roughly 15–45 minutes from an admitted warm build for wiring and public verification, assuming no new semantic discrepancy. This is a planning estimate. On the separately frozen 6eb4 source, 11 planner checks and 18 public interface checks passed. The positive stage-Cargo fixture is still waiting at its lock phase. Release qualification is tracing its owner. Its macOS success or an earlier Linux success does not qualify newer shared-tree changes. Native Windows execution still requires an eligible runner.

There is no defensible end date for the whole conversion yet. The public scheduler and disk gate still use TypeScript, existing host stores need coordinated writer cutover, and the full command surface needs route-level execution evidence. The current inventory identifies 34 build families and 38 domain root entries, with overlap and conditional behavior. [Migration inventory](public-command-migration-denominator.md) A release date depends on those results and on cross-platform execution of the same source capture.

## Actual resources and constraints

All four available agent slots are assigned to coordination and integration, policy-sized execution, release qualification, and independent verification. The Mac reported 10 logical CPUs, one-minute load 5.36 and about 1.9 GiB disk free. Load average does not measure CPU utilization. Managed cleanup was active under hard disk pressure. A scoped TypeScript compile received a 2,048 MB reservation and exited successfully. No measurement establishes saturation of every CPU or RAM. Disk capacity is the immediate constraint on parallel linking.

## Changes that would save future agent time

1. Generate a command coverage inventory from the registry. For every public operation record its actual runtime, fixture, supported platforms and last passing source digest. Use the inventory to estimate the remaining conversion and surface silent fallbacks.
2. Build and link each immutable source capture once per target and profile. Share it among checks, pin artifacts in active use, and reclaim superseded targets when their receipts are durable. This directly addresses repeated builds and disk pressure.
3. Keep one language-neutral contract corpus for the public interfaces. Run it against the independent reference and Rust, then exercise the same cases through public commands. Include cancellation, nested ownership and partial state alongside the successful path.
4. Track cold executable startup, dashboard first frame, queue wait, admission and child launch separately. Record paired public timings and tail behavior under a stated load so an improvement to validation cannot obscure slow scheduling.
5. Enroll a persistent native Windows worker and publish runner eligibility, queue reason, phase and cancellation through repo. Reuse identical fixtures and source digests on macOS, Linux, Windows and the devcontainer.
