# WASM Freshness Custody Scope

The ordinary playground engine check currently accepts a complete destination based on the artifact marker and declared file presence. A source receipt must cover the exact package consumed and published; a marker or a digest of the positive source roster is insufficient.

## Existing boundaries

- Cargo admission's source closure reads and records probed paths, but only hands them to the optional unit memo. A memo recall returns inputs, cfg and compiler environment, not the probe list. Selection returns the positive source roster and graph. Generated paths are handled separately.
- RetainedCargoSourcesV1 holds admitted positive bodies and verifies consumed checksums, but returns an aggregate absolute-path digest and closes in the WASM writer's finally before the package consumer is called.
- The Native component pass obtains invocation observations and closure provenance through a different completed-compilation pipeline. The WASM producer does not issue that completed-compilation token. Reusing the digest helper alone does not provide the underlying observations.
- cargoComponentInvocationInputsV1 selects from already captured observations. Its selection includes ancestor Cargo and toolchain probes and Cargo home configuration; it does not itself capture them. cargoProvenanceSourceV1 excludes paths outside the repository, so blindly filtering its results would discard relevant invocation facts. orderedCargoProvenanceRowsV1 supplies canonical row order and a digest once complete rows exist.
- ProducedWasmPackageV1 verifies file identities and bytes during its live scope. Its source value is the aggregate provenance, and its own recheck does not verify live source. Publication runs in the consumer after the source witness has closed.

## Required implementation boundary

A versioned language-neutral receipt must bind canonical selection, toolchain and relevant invocation context, all admitted source and discovery observations including absent probes, generated/build-script resources, and exact staged package bytes. Paths need explicit roots and safe canonical rebind rules for repository and relevant external invocation inputs; unprovable observations must fail closed. Schema and independent canonical-digest fixtures precede implementation.

Admission must retain probes on fresh traversal, same-call closure reuse and memo replay, and prove that absent paths stay absent through publication. Invocation capture must be from the real Cargo execution and include outside-repository configuration when relevant. Retained/compiler custody must survive consumer validation and atomic package publication, with race checks before and after publication. The owner must compare the receipt and outputs against current observations under the managed read lease, rebuild only stale owners, and revalidate. Neither the existing component pass nor the positive source aggregate establishes those conditions on its own.

No compiler admission, publication or owner source was modified in this investigation. The separately queued Surface producer may therefore capture the current tree without a partial freshness contract.
