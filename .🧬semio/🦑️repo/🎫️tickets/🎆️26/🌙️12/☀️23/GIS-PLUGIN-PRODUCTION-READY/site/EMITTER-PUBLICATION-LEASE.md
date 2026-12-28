# Descriptor emitter publication lease

## Finding

`ensureFreshDescriptorEmitterWithV1` builds outside its serialization callback. However, `buildDescriptorEmitterV1` calls that callback inside `withCapturedCargoArtifactsTaskV1` and `withCapturedCargoCompilationTaskV1`, before the native build and capture have released their storage operations. The exclusive `tools:descriptor-emitter:<mode>:<platform>` lease is therefore requested while the native image mapping is genuinely held shared. The prerequisite comment that the singleton is taken before any store is false on this path.

The authored lease policy sets `outOfOrder` to `observe`, so the reported line alone does not reject the request. `SEMIO_LEASE_ORDER=enforce` changes that to immediate rejection. Independently, the default policy enforces hold-and-wait, cycle, self-deadlock and strict-wait checks; actual contention can thus still refuse or delay work. The log does not prove that the active job is blocked.

## Custody and ordering

The native capture token is accepted only during the producer callback; its scoped tasks recheck the original capture and completed compiler view, drain pending tasks, and become invalid before producer cleanup. `withArtifactScratchV1` also removes its private directory when its callback ends. Moving the existing callback past either scope while keeping its paths or token would lose the required physical custody. Reclassifying the singleton or adding a blanket order exception would hide the inversion, and would not establish safe progress when another publisher holds the singleton and needs an image mapping.

A clean design is a two-phase managed candidate handoff:

1. Build without the singleton. While the native capture is live, verify and stage its executable and complete retained compiler evidence into an invocation-unique managed candidate, with actual destination custody and native/compilation rechecks. Preserve the candidate across the gap using explicit early-acquired producer lifetime/cleanup authority; do not retain image mapping or artifact reader custody across the gap.
2. Exit the native build and capture entirely. Acquire the publication singleton from the original invocation control, inspect the current publication again, and skip promotion if fresh. If still stale, open the exact candidate through a real managed artifact reader, revalidate its complete manifest, executable digest, original Cargo receipt, index, retained files, source freshness and workspace origin, and stage the shared publication under destination custody. Publish the exact request-qualified release reply as necessary, preserving the existing evidence and rechecks. Release all scopes and retire the candidate using its actual cleanup authority.

The candidate must be bounded and portable, account for cancellation/failure and concurrent cleanup, and use existing producer-pin semantics only if those semantics really cover it. The fresh inspection has a release-reply side effect, which must remain correct when another producer won publication. A unique candidate alone is not proof of GC protection.

## Verification needed

Exercise real native mapping and actual singleton acquisition under enforced order, with at least two concurrent producers: compile outside singleton, stage candidates under capture custody, release capture, serialize, fresh reinspection, one shared promotion, request-specific release reply for each applicable caller, and safe candidate cleanup. Include stale, fresh, cancellation, corrupted receipt/index/blob, source drift, failed publication, and a waiting image-maintenance writer. Assert that no reader or capture token survives its scope and no receipt validation is bypassed. Use the repository language-agnostic corpus and independent oracle conventions.

No source change or heavy build was performed in this investigation.
