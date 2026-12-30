# Capacity launcher admission investigation

The observed waiter (PID 1259, 512 MB) was reported by the coordinator; its precise source was not profiled. The current native capacity-run scheduler calls `fingerprint::observe` before its scheduler ticket and before the payload grant. That function calls `owned` for a separate interactive reservation sized by `identity::fingerprint_reservation`. The TypeScript fallback likewise calls `withCommandFingerprintCapacityV1` before submitting a single-flight ticket. Either path can therefore queue for a fingerprint reservation before the declared payload reservation. This is a source inference, not attribution of the observed PID.

The native supervisor validates the request, forwards cancellation through its owned child, and the worker executes `schedule::run`; the ticket callback subsequently calls `owned` with `Launch::Scheduled`, which acquires the declared capacity and runs the payload with a monitored, retired grant. The fallback `run` uses `withHostCapacityV1`, verifies exact retained memory and CPU, and releases on completion. Both implementations have separate fingerprint admission.

Simply skipping the fingerprint substitutes an unresolved unique identity and changes source-aware single-flight sharing. Holding the full declared grant while waiting for the scheduler may cause hold-and-wait against earlier scheduler work and change queue fairness. A safe change requires coordinating the physical grant and scheduler lifecycle, including follower release, cancellation, preemption, nested grants, and fallback routing. The existing native `CommandScope` can verify and propagate a held grant, but its capture route currently uses supplemental admission rather than the scheduled command route; its use alone does not establish correct scheduling or retirement. No implementation was changed and no test was run.

Sources: `🏃️run/fingerprint.rs`, `🏃️run/schedule.rs`, `🏃️run/🦀️.rs`, `🧭️invocation/🗓️schedule/🟦️.ts`, and `🌡️host-capacity/⌨️command/🟦️.ts` under the repository build module.

## Direct descriptor reservation

The root selector now assigns the existing policy-derived release reservation to `components describe` with the procedural ID, explicit release profile, browser facet and snapshot root when `SEMIO_BUILD_MODE=release`. The site release route remains unchanged. The language-neutral fixture and SQLite oracle cover the release descriptor and negative profile, mode, facet and component cases. The focused `repo test-file` call remained pending after 31 seconds and was cancelled; no pass is claimed. No build was launched.

## Owned descriptor budget

`componentsDescribePlanV1` constructs a component pass from discovered workspaces. `describePreparesLiveV1` excludes a named snapshot; `runRepositoryComponentDriverV1` uses the requested managed root, holds and verifies it, and calls capture only when no requested or inherited snapshot exists. This trace found no independent repository graph-plan admission in that owned-source path. The pass still plans and runs Cargo work and descriptor/transpiler prerequisites, which may need separately admitted capacity; this source trace does not prove a successful strict link.

The descriptor reservation now sums the greater of the procedural component and generic final unit ceilings with the script budget (currently 5568 MiB), without the 2048 MiB source-capture graph-plan allowance. Full site release retains its 7616 MiB reservation. The registered Bun focused test passed: 1 test, 23 assertions, 0 failures. The first invocation without the required `./` path prefix was refused and a corrected run passed. No build was launched or cancelled. The already queued process retains its previously chosen request.
