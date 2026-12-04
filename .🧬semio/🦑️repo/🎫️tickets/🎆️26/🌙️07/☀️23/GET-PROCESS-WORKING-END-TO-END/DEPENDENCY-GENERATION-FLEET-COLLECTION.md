# Dependency Generation Fleet Collection Audit

## Finding

The existing dependency-generation collector cannot be exposed as an authoritative fleet dry run without new planner and custody work. No fleet class was added and no collection was run. The signed fleet protocol accepts only the schema-defined classes; its worker pickup dispatches to worker-owned collectors, and the schema currently has no dependency-generation class.

## Existing custody

- `🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`, `collectDependencies`, resolves the dependencies partition and its `m` store from the repository budget. It holds `withNativeImageSharedReadV1` for the dependencies image while collecting, and passes the invocation cancellation signal and progress. Idle collection adds the configured time limit.
- `⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🟦️.ts`, `planDependencyGenerationCollectionV1`, checks current and retained pointers, checkout bindings, live holds, process commands, age and volume pressure. Unreadable pointers, binding records or process table refuse candidate retirement. Tombstones represent interrupted retirement and can be finished separately.
- In a real collection, `collectUnpinnedDependencyGenerationsV1` tries an exclusive resource lease for each planned generation. A busy pin is kept; an unreadable lease registry refuses candidate retirement. It re-plans while exclusive pins are held, and releases pins afterward. Removal is paged, cancellation-aware and can leave a tombstone for a later pass.
- The cache command derives the exclusive pin resource using `concurrentPinResourceV1(resolve(root), key)` and uses the existing resource-lease service, with zero wait. It must not be replaced by path-based or age-only deletion.

## Preview blocker

`collectUnpinnedDependencyGenerationsV1` returns immediately through `collectDependencyGenerationsV1` when `dryRun` is true, before any pin acquisition. `inspectDependencyGenerationCollectionV1` explicitly reports `pinStatus: unverified`. Thus the current preview can include generations protected by a live pin and cannot claim they are reclaimable. Neither result measures the bytes or inode count of candidate trees; collection reports retired generations and entries, whereas fleet result records report bytes. A signed fleet result that reports those candidates as eligible or assigns them an invented byte count would misstate custody and outcome. Acquiring exclusive leases merely to preview would itself write lease state and is not the requested read-only preview.

## Required design before exposure

1. Define a schema-first worker-owned preview result that distinguishes candidate, pinned, unknown and refused states, explicitly reports incomplete or unavailable lease observations, and does not promise a later collection will reclaim a candidate. Provide an authoritative read-only pin-registry snapshot with the same resource naming and fail-closed semantics as the lease manager; verify whether its implementation can do this without touching lease state. If it cannot, the preview must remain explicitly unverified rather than be presented as eligible.
2. Define bounded, cancellable measurements for bytes and inode entries, including tombstones, accounting for shared storage and partial scans. Make unknown or partial values explicit rather than mapping them to zero.
3. Route a new closed class through the signed request/result schema and worker-owned pickup only after the preview contract exists. Resolve the partition using the existing budget, hold the image shared-read lease, and use the exact exclusive pin acquisition and re-plan of the cache command. Surface refusal, partial work, cancellation and progress in the signed result; never allow the request to supply paths or commands.
4. Add a language-neutral fixture and independent oracle covering current pointers, bound generations, holds, process use, live and unreadable pin registries, pressure, interrupted tombstones, cancellation, partial scans and concurrent changes; test the actual worker route and supported platforms.

## Operational boundary

The observed directory counts alone provide no provenance or proof of idleness. The worker preflight Bun-cache failure and zero-eligible earlier fleet sweeps do not authorize a raw filesystem sweep. No remote worker was mutated by this audit.
