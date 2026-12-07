# Signed Hub native deadline and custody audit

2026-12-06. Read-only audit; no running process changed.

## Observed timing

The 87f supervisor log supervisor-1796535715223-66959-hub.log was launched at 05:41:55.223 UTC. Its sampled output reports compiler activity still running after 3,041 seconds. It contains no issued absolute deadline, deadline epoch, or native child policy event; therefore its exact authorization expiry cannot be established from that phase log. A 09:41:55 deadline cannot be inferred merely from the launch timestamp.

The preceding 960 supervisor-1796518169127-40237-hub.log launched 00:49:29.127 UTC and last reported still running after 15,954 seconds (4h 25m 54s), before its abrupt end around 05:17 UTC. Its log does not establish a termination cause. This observation rules out treating four hours as a universal elapsed ceiling on the complete native production chain.

## Source authority and scope

The native orchestration policy declares maximumElapsedMilliseconds 14,400,000 and idleMilliseconds 3,600,000. nativeChildDeadlinePolicyV1 and nativeCallerPhaseV1 in 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts intersect that nonrenewable child grant with the original parent; progress does not extend its maximum. The actual original issued deadline may be shorter and is not visible in the sampled 87f log.

The dev Hub entry in 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🟦️.ts directly invokes its Hub owner under issued control, requested milliseconds zero, which retains original authority. In 🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts:490–497, withRepositoryCargoPreparationV1 closes its bounded preparation callback before snapshot and native build. Catalog retained component preparation opens a separate bounded scope in 🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/📸️retained-component/🟦️.ts:17–25; the prepared claim is sealed and borrowed under the host context after that preparation. These are separate scopes, not one proved four-hour child spanning initial preparation, Hub build and whole catalog. Other inherited or producer-specific bounds still apply and must be established from their actual authority, not assumed absent.

## Reuse and a safe future boundary

withBuiltLocalHubHostV1 binds the current producer observation to the exact published binary digest, size, permissions and retained snapshot under active callbacks (execution/🟦️.ts:440–475). It invokes the producer before opening the publication reader. A repeated exact-cut invocation may benefit from valid Cargo cache entries, but the inspected API does not provide a durable resumable in-progress producer or a free-standing Host that retains source authority after its callback ends. A raw published executable or directory is insufficient evidence of this binding.

Catalog resumable phases exist, but the retained generation resume key includes a newly random nonce per production, and retained source and verified actor claims are scoped. Existing persisted phase files alone do not establish authority to resume a different invocation.

If measured authority later shows that an individual bounded operation cannot complete in its grant, a durable split should explicitly issue independently bounded producer and consumer operations. The producer must atomically seal a durable receipt binding exact retained snapshot digest, recipe, toolchain, successful compiler observation and content-addressed output. The consumer must reacquire and recheck that same retained cut and receipt, then mint a fresh bounded Host/source authority under the original authorized workflow. Catalog checkpoints would require stable source, producer, toolchain and actor identities with content hash verification and fresh claim validation before reentry; final publication remains gated by GIS laws and current-pointer comparison. This is a design direction, not an existing supported API or permission to extend an expired lease. No redesign is warranted solely by the present four-hour premise.
