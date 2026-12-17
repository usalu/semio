# Resident Start Routing Investigation

The pinned client waited for implementation `0d4f787876739c5a32c22ce29728c0c9fdb84d3e7edeec3e047a4825d2317804`; the service it started (PID 58323) published implementation `8759898b4184b277b6c3c82768435a67a1c1b5b37d8ca995778e6c9ec3af5eff` and listened at tag `990a598a2bf3`. A listener alone does not establish that the waiting client can use it.

`spawnHostServiceV1` strips the client's sealed partition and door variables before launching the detached service. `hostPlanAllowsFallbackV1` intentionally disables fallback and changing identity for a sealed door digest. The client therefore probes its original endpoint while the service publishes a different one. `source.served` is the latest service heartbeat phase and is not evidence that the listener is still starting.

The existing host-seal tests specify the missing handoff: pass a separately validated partition-group digest and select that exact retained group in the launcher; reject a missing group. Current production contains no `HOST_SEAL` implementation. Passing only the original door digest to a service running different code would misrepresent its identity and is unsafe. The current pinned attempt cannot safely attach to the mismatched service; a corrected launcher and newly promoted seal are needed.

Implemented the specified group-digest handoff in the resident spawn and trampoline. The launcher repins only a retained usable group, validates entry and required kernels, consumes the handoff variable and releases its pin. Focused native Bun tests passed: 5 tests, 18 assertions, covering spawn sanitization, tree drift and unavailable retention. This does not establish that a real managed service has completed startup; verify through the managed end-to-end run.

Added a language-neutral JSON fixture for seven valid and invalid seal-admission cases, independently checked with Ajv against its schema. The focused native Bun suites passed again: 5 tests and 28 assertions, including the retained selection cases.
