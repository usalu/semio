# Sourcing Closure Reduction

## Closure map (lock-graph, normal+build edges)
- Windows/Beams/Slabs components each resolved 797 lock packages (~949 compile units per the CF audit). The only reason: `semio-s-artifact-sourcing-curation` was a dependency solely to name `WindowsModule`/`BeamsModule`/`SlabsModule`, `SourcingModule`, `TypologyNode`, `ObjectKind`.
- That edge pulls curation domain/schema/operations/inferences/tests, the whole stdio family (binary editor + io-registry, json, zip, semio-* members, deflate, xml) and `semio-s-artifact-stdio-json-tests`: roughly 230 packages and the heaviest units (binary io-registry peak 6 GB, binary editor 5 GB, curation 3.6 GB).
- Remaining closure after cutting that edge is the `semio-plugin` closure (562 packages) which the extension bundle API legitimately needs.

## Changes
- New production crate `semio-s-artifact-sourcing-curation-catalog` at `...curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📚️catalog/` (deps: value, dsl, dsl-record(+derive), dispatch-macros only; adds 0 packages beyond plugin). Owns `TypologyNode`, `GeometryRecipe`, `ObjectKind`, `SourcingModule` (+ `dyn_enum` capture), Beams/Windows/Slabs/Reuse modules, `SOURCING_AUTHORED_MODULE_IDS`.
- Domain crate re-exports these (`pub use`), presence items 3/4 re-export from catalog; `SourcingModule::preview_mesh` (unused) removed so the trait carries no mesh dependency. `dyn_enum_close!` closes over the catalog's `__semio_dispatch_SourcingModule`.
- Windows/Beams/Slabs packages depend on the catalog crate instead of curation; their tests use catalog types; workspace deps repointed.
- Registered in curation workspace members, `📋️build-owners.json`, curation `📜️script.ts` packages list.
- Lockfiles hand-patched (the Cargo ingress could not resolve non-root manifests): catalog package added in curation, bridge, hub, fixture-sweep; extension locks pruned to their reachable set: 797 -> 567 packages each (-230, -29%).

## Not done
- `semio-s-artifact-stdio-json` still links `semio-s-artifact-stdio-json-tests` (runtime codecs live in a test-named package). Needs a codec package extraction in the stdio taxonomy; affects the Hub stdio path and the main `sourcing` component. Not attempted unverified.
- Making curation's heavy stdio features optional for the main `sourcing` component: not attempted.

## Verification
- Not compile-verified. `repo cargo check` on non-root manifests fails in the ingress ("Cargo workspace path escapes repository"), and `repo run ...:test` failed on the graph service ("exact managed workspace Source binding required"). Static checks only: manifests/paths exist, lock entries consistent. Next step: run the three extension `:test` targets and the curation domain tests once the services recover.
