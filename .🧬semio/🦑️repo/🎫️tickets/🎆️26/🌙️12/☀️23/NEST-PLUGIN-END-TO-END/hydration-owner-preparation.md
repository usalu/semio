# Hydration owner preparation

The retained Envelope handoff must prepare each original catalog constructor ticket before transferring the catalog. Closing the catalog here would retire the capabilities required by the recipient. `step_prepare_envelope_owners` quotes the constructor demand, preserves the catalog when denied, performs one admitted constructor step in the original effect, and records the resulting work and retained progress. The existing mounted-catalog test specifies denied-item behavior, stable owner identity and eventual constructor completion.

The native production build is being retried by the coordinating agent. The existing hydration unit tests also reference `envelope_with_owners_ready` and `take_envelope_with_owners`, which have no definitions in the repository; this prevents running those tests until the separate handoff API is restored. No independent full build was started.

## Typed handoff contract

The sole handoff call in the current repository is a denied-grant test with an untyped diverging callback; no production recipient, construction demand, success result, or error ownership contract exists. A safe handoff needs a typed recipient that quotes its construction, an empty receiving slot, admission of the complete transfer and allocation under the original effect, and an error result that returns both original envelope and catalog without dropping either. It must record physical allocation and work before marking hydration terminal. The test only constrains denial and cannot determine the funded API or establish these properties. No speculative handoff API was added. The existing regular `step` path still closes the uninstalled catalog; the new retain-catalog branch only runs for `step_before_envelope_handoff`.
