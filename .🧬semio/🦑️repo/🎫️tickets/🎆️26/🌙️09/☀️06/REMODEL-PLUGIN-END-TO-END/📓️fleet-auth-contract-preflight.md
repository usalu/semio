# Fleet authentication contract preflight

Read-only source comparison, 2026-12-30; no credentials, configuration values, network requests or builds were inspected or changed.

- `🏗️build/🚢️fleet-status/📥️readers/🟦️.ts:188–198` calls `🌐️remote-execution/🚢️status/🟦️.ts`. Its scheduler load request (lines 48–54) uses the execution audience and submit role through the shared `remoteCacheFetchV1` transport, with an explicit worker token if configured. Its subsequent cache-status call (lines 91–103) uses the cache audience and the transport's cache-read role. Cache observation failures are propagated separately.
- `🌐️remote-execution/🚀️offload/🟦️.ts:214–216` selects signed submit identity for the published fleet endpoint when its signer exists; `🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts:207,274` passes that session into gRPC, signing for submit/execution when selected. The alternate path uses its configured execution token.
- The scheduler's `🌐️remote-execution/🖥️server/🟦️.ts:214–227` gates gRPC submissions under submit/admin roles and rejects unauthenticated content, and gates its HTTP status under worker/submit/admin roles. These are compatible declared role/audience boundaries.
- `🌐️remote-cache/🛰️fleet/🟦️.ts:158–197` selects the named-endpoint signer or configured token under its own cache/execution audience. The status reader and run path do not use one undifferentiated request: the former also observes the cache gate, and the latter submits gRPC to the execution gate.

No precise software mismatch was established by this static comparison. A cache-status HTTP 401 and an execution gRPC status 16 can arise at different gates; their shared cause, active endpoint selection, credential validity and server configuration are not established here. An authorized operator must inspect the relevant service's ordinary authentication and identity diagnostics without disclosing secrets.
