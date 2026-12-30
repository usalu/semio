# BIM release continuity

The committed Pages cohort uses IndexedDB `semio-site` with `documents` and `pictures` stores. The managed static publisher currently builds a separate `semio-static-store` schema and a different worker. The [storage audit](storage-continuity-1229.md) found no shared read path. Retain the existing Pages layout and same document store for this release. The matching browser application shell and component still have to come from one verified source cut. The private site source differs from NEXT in renderer input paths and BIM inference and cannot be reused as evidence of that match.

## Previously published assets

- Committed `/Users/ueli/.sbct/pubtest/release.json` SHA-256 `0d7e647a77972d54d976d285cfad7628b1654596ff1c2e7c67d27a96bcb2ef79`. The 1,355 committed blobs and mode bits match Pages HEAD.
- Current `/Users/ueli/Documents/bim.semio-tech.com/release.json` SHA-256 `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`.
- The release catalogue reader verifies both pins and the combined 264 large entries against the full reviewed Pages inventory for eight immutable trees. Receipt `20261229T115913552Z-12371-53fc0u`.

The existing finisher now accepts independent `--previous RELEASE_JSON SHA256` triples and requires a fresh output directory immediately under ticket `🗑️generated`. It bundles those immutable catalogues into the worker without copying their files into the candidate. A mismatched pin, malformed catalogue or conflicting immutable URL rejects. The finisher cannot target the Pages checkout. The unpublished 17b and its committed predecessor remain available as verified test inputs.

The `pages-install.ts --seal CANDIDATE COMPONENT_SHA256` operation checks the current immutable tree inventory, the hosted size and path limits, the component and the transpile receipt's component identity. It creates the repository's standard asset ownership receipt from the verified bytes. A seal binds the candidate bytes for the subsequent browser and install checks. It does not certify performance, behavior, complete transpile evidence or compiler provenance. The existing managed installer checks the accepted receipt, rechecks the exact Pages baseline, and verifies or rolls back the full install before discarding its journal. The 17b-format upgrade probe needs the report's verified union of old files and new-only candidate. See [RANGE-1229.md](RANGE-1229.md).

The new candidate is not yet available. The retained build's longest logical asset path would become 267 UTF-16 units under a physical ticket output named `p`. Four files exceed the managed 256-unit ceiling in that historic inventory. Measure the actual managed Vite output and shorten the release's generated owned paths through its naming policy if still necessary before packaging.

## Verified harness changes

- Browser harness now exercises each of Duplicate and Paste in Place twice in one document, and verifies one history step at a time. Native JSON opening compares wall IDs, names and axes after creating a blank document. The fake browser handles the blank-document command. All 21 harness tests passed, including neutral round-trip cases (`20261229T115200399Z-91457-qfaihw`).
- The acceptance runner identifies the active hashed module tree from the immutable local release catalogue and retains native compilation and transpile checks. The route and runner tests passed 30 cases (`20261229T115444617Z-99583-if6sf6`).
- The 11 release naming and receipt tests passed against browser SHA-256, Bun hashing and the real promotion reader (`20261229T115913322Z-12372-mkci7q`). The rollback and install rehearsal passed (`20261229T115702843Z-6216-l8xycf`).
- Large-model and rapid-input test outcomes are now fail-closed. See [REGRESSION-GATES-1229.md](REGRESSION-GATES-1229.md).

These are harness and fixture checks. No browser validation or real Pages write has occurred since the resume.

## Current managed compilation

The two-job prototype WASI check `20261229T112441656Z-73626-lhj5yv` reached local NEXT crates but repeated eight rounds of admission timeouts for compiler units. It was cancelled with exit 130. The one-job retry `20261229T115132228Z-88608-g7rs7s` uses the same warm shared lane `p00d92`. It waits for the repo governor's 1,664 MB startup grant. The 143,239-file NEXT inventory while the new check was queued matched the previous SHA-256 `22ed74e224af5af2f370410dd35667096380e43441e1e4abc22ea0889e031e78` (`20261229T115735988Z-7544-as70ck`). Neither receipt is a passing compile or a deployable artifact.

The later [cohort/browser rehearsal](COHORT-BROWSER-1229.md) can bind either committed content or the reviewed current 17b checkout and uses the managed Chromium launch policy. SwiftShader run timings need a matching baseline before comparison with older Metal timings. The combined 63-test ticket run `20261229T121057035Z-42834-4dgz0s` passed. It includes a real worker bundling and candidate receipt rehearsal on synthetic inputs plus refusal to overwrite that output. It does not launch a browser.

When the cancelled parallel Cargo command collected its exit, its optional offline graph capture reported `addr2line v0.26.1` was absent from the registry cache. Restore that exact dependency through the governed dependency ingress before relying on a capture or offline lock which reaches it. The capacity loop has repo blocker `g1-m15-675`. The local fleet leaked-processes dry-run returned no result before its deadline. No unrelated process was stopped.

The loopback transport rehearsal `20261229T121413252Z-50517-t7wxzc` validated the two actual previous asset cohorts using the pinned full inventory, separately for committed and current 17b. Each served the same 16 requested bytes with HTTP 206 before and after switching to a synthetic new-only root. That root supplied the page, and worker and Git metadata requests did not fall back. The two real Pages inputs were opened read-only. This exercises transport and trust boundaries, without exercising browser IndexedDB, an exact new component, or performance.

At 12:13 the only host telemetry marked free was g1-m01 and g1-m12. The fleet readiness check refused g1-m01 because the operator disabled its readiness roles and g1-m12 because its readiness record was stale. Native Cargo still awaits capacity. No operator settings were changed.

The room comparison now checks each file against the SHA-256 recorded at download and refuses missing, interrupted, or stale evidence. Both neutral export-custody tests passed (`20261229T122601418Z-5070-cujsmc`). The new [Office IFC profile gate](OFFICE-PROFILE-GATE-1229.md) uses the pinned IfcOpenShell reader to verify geometry, identity and family binding. Its fixture checks passed. Both still require the fresh browser release for meaningful product acceptance.
