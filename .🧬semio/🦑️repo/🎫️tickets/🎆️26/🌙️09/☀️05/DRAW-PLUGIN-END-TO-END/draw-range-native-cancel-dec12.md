# Draw Range Native Cancellation Seam

The reactor Shell Message event is the lowest existing event seam that avoids command ingress. It already parses exact typed-result acknowledgement and routes the owned receiver through runtime ops to a PluginApp method. A new distinct exact cancellation control needs a paid retained source, authenticated Shell and worker-issued actor scope, operation and generation, and a discriminated outcome. It must not infer acceptance from the existing action empty result.

The current instance operation-progress cancellation branch checks actor, instance and generation before setting the exact cancellation lease. Extracting that state transition into an allocation-free PluginApp control method would let the event reuse it without command ingress. Existing OriginalIntentActionSource admission and validation show how to retain OriginalSourceBinding, native receiving identity and original source cell over yields. A control must keep those guarantees and bounded paid reply custody. The poll lane is serialized, so control can only be admitted between bounded child calls.

The p43afb cached real framework job, value, kernel and actor metadata can typecheck a separately factored decoder and admission helper without API mocks. It cannot alone prove actor lock availability, worker scheduling, receipt delivery or mounted component behavior. No code was changed.

## Real Jobs Crate Check

The full semio_plugin_instance_jobs root was typechecked in no-codegen mode using its exact p43afb cached source snapshot, 45 fingerprint-matched direct dependencies and the archived cancellation operation-progress overlay. The archived base matched the cached source byte-for-byte. The check reached the staged method and returned E0609 at operation-progress.rs:109 because cached CapabilityExecution lacks result_protocol. The field exists in the separately staged manifest change, so the cached dependency is stale for this composition. No other errors were reported; this is not a successful full integration check.
