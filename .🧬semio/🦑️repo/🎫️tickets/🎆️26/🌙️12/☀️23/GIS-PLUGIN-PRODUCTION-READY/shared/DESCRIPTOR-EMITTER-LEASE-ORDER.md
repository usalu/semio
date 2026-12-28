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

## Concrete code locations

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🥾️prerequisite/🟦️.ts:43`: initial inspection, build, serialized reinspection and deduplication.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🟦️.ts:95`: `publishing` is invoked from the live native and compilation capture at lines 97–107; the exclusive singleton is acquired at lines 205–208. Fresh inspection at lines 188–202 also writes the release reply when appropriate.
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts:312`: capture view issuance, verification, pending-task drain and scope expiration at lines 312–334.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/💾️storage/🟦️.ts:44`: scratch ownership and removal; `⚡️caching/📦️artifacts/🟦️.ts:27` supplies scoped funded destination and publication.
- `🧰️framework/🔨️modules/🏃️process/🔒️leases/🧭️order/🔣️policy.json`: `outOfOrder` is observe while hold-and-wait, cycle and related rules are enforced. The mapping is rank 7 and `tools:` singleton rank 2.

The active run did publish and complete the emitter at 20:43:50. That is consistent with the default observation-only ordering rule and does not establish progress under enforced ordering or contention. The earlier snapshot was cancelled at an outer boundary before components; no inference about the corrected release follows from that cancellation.

## Release emitter freshness, 2026-12-26

Run 42195 compiled from `/Users/ueli/.l/3f08/c/dc51712c2ee1`, confirmed by its compiler output. The shared emitter published at 20:43:50 UTC has a successful retained release receipt and index naming prior snapshot `/Users/ueli/.l/3f08/c/2ba553c08ff7`, full snapshot digest `2ba553c08ff712c3fef499b6bc6bbf65d19ad2023f2baf21903b9456f57ceeaf`; the new snapshot digest is `dc51712c2ee103b35b68cb9743048ec514bab4f42482e29339f2395d65ef4d82`.

A diagnostic comparison of all prior receipt-hashed files beneath the old snapshot to their counterparts in the new snapshot found one difference: `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs`, from SHA-256 `dbdad2d8346f602f73e2279d1ecd6296dc73646e6f70643c5ee59adba61edb9f` to `69ad8180680070c8147530311c0b8a5dccb54ee8cdfd584c08237bfdc456c98b`. The change adds `selection_outline_json` and a scene lane, so it is substantive. `staleDescriptorEmitterInputsV1` maps old snapshot paths to the requested root and rejects changed receipt-hashed inputs. The rebuild is therefore expected; the scheduler hit does not establish that the previously published executable is current for this source. These direct diagnostic reads are not a substitute for the managed artifact reader and its custody checks.

For ordinary `components describe` release, `runRepositoryComponentDriverV1` snapshots even when `--snapshot-sources` is absent; the flag does not select live source. Its ordinary release branch does inspect the shared emitter against that snapshot and retains full receipt/physical custody checks before using it. The separate `dev workflow` retained-model path calls `withPrivateReleaseDescriptorEmitterV1`, which builds against its exact snapshot and request-qualified handoff; that observation should not be confused with ordinary `components describe`. No source code or build state was changed in this follow-up.
