# Retained bundle reads the cut

Both audit findings were confirmed by reading the code.

1. The GIS cold-map laws ran in the live origin. `runRepositoryExactCargoLaws` took its root from `getWorkspaceRoot()` and ignored `cwd`, so manifests, the lockfile preparation and the Cargo inputs were all live.
2. `withTrustedCargoCompilationPacketsV1` used the single `workspace` argument both for the compiler and products stores and for authenticating and reading packets. A cut-origin packet read against the live workspace gives "Unadmitted completed compiler physical read" or an origin mismatch.

## Change
- `📸️ repositoryExactCargoSourceV1` in `🧰️framework/.../🏃️process/🦀️cargo/🎯️exact/🟦️.ts` plus new option `sourceRoot` (also on `ExactCargoLawRequestV1`). The cut owns manifests, cwd, preparation and `withRepositoryCargoInputsV1` (`sourceRoot`, `cwd`). Refused: relative cut, `cwd` other than the cut, a manifest outside the cut, a package missing in the cut.
- `withTrustedCargoCompilationPacketsV1(..., source = workspace)`: `CurrentPhysicalOwnerV1`, `readTrustedCargoPacketDataV1` and the physical path resolution use `source`; the authority check and the stores stay on `workspace`. The retained catalog passes `resolve(sourceRoot)`.
- `validateAndPublishTrustedStdioGisCandidate(..., stalePlan?, sourceRoot?)` and `proveTrustedGisColdMapComponentV1(..., sourceRoot?)` carry the cut from `withRetainedMaterializedTrustedCatalogBundleV1`; non-retained callers are unchanged.
- The strict checks stay: line 71 (packet origin must be the cut), the observation recheck, and the existing foreign-workspace refusal in `readTrustedCargoPacketDataV1`.

## Tests (pass)
- `🎯️exact/🧪️tests/📸️retained-source/🟦️.test.ts`: cut plus drifted origin fixtures; cut selection passes, tampered selections refuse.
- `🧱️materialized-bundle/🧪️tests/retained-cut.test.ts`: AST wiring of the packet read and the cold-map call.
- `retained-body.test.ts` updated; the cargo packet tests still pass.

## Not verified
No cargo run. The cold-map laws were not executed end to end in a cut, and the packet read was not run against real packets. The tests were written together with the code, not strictly failing-first. The actors path (`🎭️actors`) is the live checkout path and keeps `workspace`.
