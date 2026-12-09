# Uncaptured provider require refusal

Root cause: the providers loader's computed `requireModule(path)` site is declared with all provider modules as roots in ComputedImportSites (authorizers schema, added 15:28 today, with the law test "the provider loader roots equal the provider designation"). The `repo` front door ran the explicit-promotion sealed snapshot from 13:43, which predates the roots, so its resolutions lacked `semio-root:` entries (declared:false, targetImage:false). Drift is only announced under the explicit promotion rule.

Second blocker (16:38): a peer moved the loader transport to a content-addressed file (launch/🟨️.mjs) while the sealed store kept an eval-transport loader; every start died with "Actual single evaluated immutable loader required" (exit 75).

Fix: `SEMIO_REPO_SEAL=promote repo graph` re-promoted all sealed snapshots. Structural guard: `capturedLoaderTransportHoldsV1` (launch/🟨️.mjs) is checked by the trampoline; a sealed pointer whose loader is not of the file transport is dropped, so the start promotes the tree again instead of running it. Test added in launch/🧪️tests (fixture `evaluatedTransportLoader`).

Verification: the dev-raster-react-prototype run logs "Cargo manifests are valid", then fails in the resident graph service with `firstConflictStreamV1 is not defined` (👁️observation/🟨️.mjs, peer edit). `repo cargo ... --manifest-path ✏️s/...Cargo.toml` fails with "Cargo workspace path escapes repository: ../../.l/3f08/s/repo-5/..." (snapshot-root vs live-root mapping, native-build caller-source area).
