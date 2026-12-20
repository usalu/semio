# Retained Hub Cargo Lane

The retained Hub owner entered `withBuiltLocalHubHostV1` with a pinned snapshot path but no compiler lane authority. Its initial `buildAdmittedCargoArtifactsV1` consequently failed the compiler product admission requiring an original source cut.

The Hub build now holds the existing frozen release lane for the exact snapshot and passes its scoped token through the Cargo admission interface. The lane verifies the snapshot root, origin, digest, issued invocation, descendant control, and lifetime. Compiler admission remains strict. The provider forwards the request to the repository Cargo owner.

The focused snapshot Host regression first failed because the token was absent. After the change, it and the frozen release custody suite passed: 2 tests, 117 assertions, run `20261220T031018374Z-54689-5f9cms`. A full matrix run remains necessary to verify the complete retained route.

A broader existing Hub host AST suite had 28 passes and 4 failures (run `20261220T031109362Z-56227-3z8i7g`): published-reader source shape, private development Hub snapshot, CAD root, and capture-order expectations. These assertions are unrelated to the added lane token and were not altered.

## Baseline triage

The exact pre-change `0074466fafce` sealed source produces the same four failures (27 passes, 4 failures, run `20261220T031231676Z-58652-kf24e1`). They predate the retained-lane change:

- The published reader assertion expects the old direct executable and unchanged store environment. The actual reader passes its pinned executable and `publishedCargoExecutionEnvironmentV1` while retaining the reader control; this is a source-shape mismatch, not evidence that the retained route fails.
- The private Hub test requires a literal `holdCheckoutSnapshotV1(workspace,id)`. The explicit retained path instead holds `withExistingCheckoutSnapshotV1` around the build and Host. The ordinary original-source path uses `holdCheckoutSnapshotV1(workspace,basename(originalSource))`. The focused Host behavior test checks hold/build/release and the actual retained route uses the explicit path.
- The capture-order test demands a literal `captureCheckoutSnapshotV1` call, but the live-source branch calls `withCheckoutSnapshotV1` after preparation and the shared preparation lease. The current matrix supplies an existing retained snapshot and does not enter that fresh-capture branch.
- The CAD root assertion finds no direct `withBuiltLocalHubHostV1` call in its file. This separate CAD test route is not used by the Process matrix; no conclusion about its independent behavior follows.

The sealed baseline establishes when the failures existed; source inspection and the focused fixture establish their relevance but do not substitute for the live matrix run.
