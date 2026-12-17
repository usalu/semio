# Original Query ABI Compile Blocker

The v85 macro expands two `plugin_artifact_query_original` references, but runtime document operations no longer define that function. The prior authored function was intentionally refusing candidate hydration; restoring that stub would not implement the query.

The `codec.wit` still declares `query-original`, the core macro still exports `semio_owned_query_original_v1`, and Hub's trusted guest-codec fallback still calls the now-absent `codec_query_original_observed`. In `query_session_original`, protected identities use the Source-bound retained query job, while non-protected identities still call `VerifiedNativeArtifactCodec::query_original`, which can fall back to that guest call. Consequently the immediate ABI cannot be safely removed solely as a compile repair without addressing the real generic host route. The bounded route obtains a host lease, protected actor, Source and paid close through `GuestRelayOwnedQueryCall`; the immediate codec signatures carry neither that ownership nor the bounded job lifecycle.

A complete repair requires either migrating all guest fallback identities to declared Source-bound query jobs and then removing the immediate WIT/core exports and callers, or implementing a real authenticated owned job adapter with its lifetime carried by the host. This inspection made no runtime or ABI edits and did not verify a build.

## Migration

The only registered original-link guest producer found in the repository is `layout.original-query`. Layout's separate edge factory serves post-apply context. The obsolete immediate WIT and owned-core exports and their obsolete owned JSON types were removed. The Hub route retains the protected Layout job and linked native callbacks; an identity without a declared query producer resolves to semantic absence. The actor-input wire variant was retained pending its independent bounded use.

Rust parser checks passed for the two changed framework Rust files. The ticket `check-original-query-abi.py` passed its retired-symbol and retained-factory consistency checks. Full component build and the Hub three-route behavioral fixture are in the integration lane.

## Hub route correction

A fresh source scan also found that the linked ArtifactCodec type no longer has the original_query member or query_original_from_pair method. The abandoned trusted-catalog fallback was therefore stale in both its linked and guest branches. The Hub now calls the registered protected job for the exact Layout artifact identity. Other verified artifacts take the existing absent result after the same candidate size and cancellation checks and before revalidating the document lease. Missing originals and available hashes still come from the protected job and retain their distinct meanings. The hosted codec law asserts that linked and unlinked general codecs do not imply original-link query capability.

Rustfmt parsed the Hub route, obsolete-caller removal, and modified hosted-codec law. A focused static ABI check passed, and a fresh search found no obsolete runtime or export symbol in affected owners. The v86 check targets the final WebAssembly component, and a separate verifier is waiting to compare the raw artifact, staged receipt and both served origins. That verifier then runs both rapid-reset scenarios against the exact candidate digest.

The portable route fixture passed five cases. The probe compiled and executed the production Rust predicate with the exact production constants. A separate SQLite exact-key lookup returned the same protected and absent routes. This verifies route selection for the genuine Layout identity, both partial matches, and the two FEM identities. It does not exercise a live protected query or its lease.

[Portable fixture](./original-query-routes.json) · [Rust and SQLite verification](./check-original-query-routes.py)
