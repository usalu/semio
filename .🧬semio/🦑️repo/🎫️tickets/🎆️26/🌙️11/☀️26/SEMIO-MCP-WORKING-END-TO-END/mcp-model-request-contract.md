# MCP Model Request Contract

The isolated `📦️component-models/🚀️child/📜️contract` module defines a closed version 1 request with source and catalog digests, plugin ID, crate path, package name, mode, and a derived component-model target. `parseMcpModelRequestV1` validates the wire shape, relative path segments, mode, catalog digest, and target derivation; it returns a frozen copy. The JSON fixture supplies portable acceptance and rejection cases; its test compares target construction with SQLite.

This parser authenticates nothing. A caller must separately require the live held checkout and original descendant control, inspect the selected publisher against its current receipt, verify the package and declared target, and recheck custody and catalog after execution. The current publisher inspector verifies the row and package but does not establish a declared target; therefore this contract must not be used as build authority. A real narrow issuer and child transport remain outstanding.

Validation: `repo test-file` was requested for `🧪️contract.test.ts`; its result is subject to capacity admission.

## Declaration Projection Investigation

`componentStageTargetV1` reads the component identity from one manifest. The actual generated target comes from `componentBuildTargets` in the repo inference graph. That module's `wire(registry)` sets mutable module-global dependencies, including the TOML reader, target wrappers, path normalization and toolchain policy. Calling it with invented registry ports would project a substitute and overwrite the shared singleton. The inference index wires the real registry as part of its revisioned graph, but does not expose a narrowly bound target projector. Importing that index and calling the static module would use the running implementation revision, with no proof that it is the retained checkout's revision. The exported owner discovery functions require broader graph machinery and likewise do not by themselves establish that binding.

A safe production resolver needs an owned, explicit projection service with authentic registry dependencies and a verified implementation revision bound to the held cut, or another existing cut-bound admission service. The helper must then compare the verified publisher and manifest, projected script, manifest, facet and mode under live custody. No production resolver, launch or duplicate target derivation was added in this investigation.

## Shared Intrinsic Projection

The generated-target owner now exports `generatedCargoComponentModelArgumentsV1(manifest, manifestPath)`. It returns `undefined` for non-components, rejects a component without the required cdylib or a non-portable relative Cargo path, and otherwise returns the immutable canonical driver argument vector. The driver path is authored in the generated-target table. `componentBuildTargets` consumes this projection for component eligibility and serializes the model command with the same quoted driver and manifest paths as before; its registry policies remain unchanged.

The focused Bun test reads the real Note manifest, checks the exact argument vector and graph command against an SQLite serialization oracle, and exercises role, library and path refusals. It passed: one test, 11 assertions. This intrinsic projection does not prove that its manifest, loaded implementation or publisher belongs to a held cut, bind a mode, or grant a launch; those checks remain at the admission boundary.

## Held Publisher Selection

`resolveHeldMcpModelRequestV1(handle, invocation, control, catalogRoot, missing)` returns frozen `{request, args, catalog}`. It requires the live original checkout custody and descendant control, limits the catalog to the cut, observes its selected publisher, physically reads and checks a bounded canonical manifest, compares its package, component package identity and role with the publisher, uses the shared intrinsic projector, then rechecks the exact catalog generation and custody. The request binds the source and catalog digests and mode. It is not a child launch authority; loaded projector revision binding and child admission remain separate obligations.

The publisher observation now includes its verified role. `verifyMcpSnapshotCatalogV1` returns frozen `{sourceDigest, catalogRoot}` after its existing snapshot and receipt checks. The selection test passed with real Note manifest bytes and mocked custody and catalog boundaries (one test, eight assertions). Publisher physical-read, receipt-observation, selected-publisher and held-snapshot tests passed (five tests, 34 assertions); the latter validates the returned cut digest and catalog path.

## Publisher Package Identity and Loaded Source

The deployed row type contains `packageId`; source discovery derives `pluginId` from the `semio:` component package ID. All seven entries of the available generated-projection fixture follow that mapping, but the deployed schema itself supplies both fields. The publisher observation now returns its exact verified `packageId`, and selection compares the manifest against that value rather than reconstructing it. Focused selection and publisher tests passed (three tests, 35 assertions), including a package identity mismatch.

`bindCapturedPhysicalSourceV1(root)` exposes compiler-captured source digests and bounded text when the capture's root matches; it can return no capture. `implementationPinnedV1()` indicates a pin is active and does not by itself prove correspondence with a held checkout. A cut binding would need fail-closed proof for the complete loaded projector dependency closure against held-cut bytes; neither API alone establishes that proof.
