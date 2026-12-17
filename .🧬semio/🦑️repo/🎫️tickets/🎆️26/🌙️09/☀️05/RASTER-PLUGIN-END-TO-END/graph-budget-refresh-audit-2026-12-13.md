# Graph Budget Refresh Audit

Run 20261213T123343908Z-84500-z4wluq reused resident PID 5896 under an equivalent service revision and refused os-hub:dev-collaboration at the old 1,000-owner default, despite the live budget schema declaring 2,000 and observed refusal 1,553. The budget module statically imports its JSON, so a fresh graph inventory does not reload the running process module.

The documented repo service host stop drains running requests; normal graph-dependent invocations start the service on demand, or repo service host start starts it detached. This affects the shared per-host service and its remote-cache endpoint; no stop or restart was run. Verify the new process and budget after a managed restart, and verify the promoted snapshot contains the new row.

The service equivalence test hashes hostServiceRevisionPathsV1. Read-only run 20261213T123758588Z-88519-wzrg0x called that function and found no graph admission budget files, despite the static budget import. The missing dependency from service revision identity explains why the changed budget did not trigger a new generation. A durable repair should add the budget module and JSON to the revision dependency closure and test that a budget-only change changes identity and starts a fresh generation, while an unrelated change remains equivalent. The restart is a workaround, not a proof of that repair.


The durable fix names the budget TypeScript module and its schema in HostPolicy.serviceRevisionFiles. A language-neutral host-components fixture now requires both entries, and the independent Python test checks their presence and computes the full revision digest. The new scoped identity test separately changes each file in an isolated tree and checks the revision changes. The test was RED at 20261213T123843597Z-89188-rrtu7l before the policy change; the complete revision suite passed 8 tests at 20261213T123920741Z-89735-iklq55. No service restart or managed build was run by this work.
