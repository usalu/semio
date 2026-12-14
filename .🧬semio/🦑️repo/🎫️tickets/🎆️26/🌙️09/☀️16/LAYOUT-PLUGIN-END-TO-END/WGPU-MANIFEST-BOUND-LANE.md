# WGPU Manifest-Bound Lane

ManifestBoundLane borrows the actual completed WorldManifestCursor and its exact UiDocumentTree. Funded birth derives the frontier, lane extent, count and hash from that cursor. Each reserve, stage, placement and content-hash operation rechecks the active window generation and cursor/document binding; stage gets the next expected resource only from manifest.segment(current ordinal). Refused or stale operations leave ownership in the donor, staging owner or lane. Cancellation and controlled close remain available when the window is stale. No duplicate scanner, runtime receiver handoff or byte representation change was introduced.

The cursor birth contract still requires its caller to authenticate the selected scene reference against the current scene; the production SceneResourceDriver already performs that independent check. This wrapper alone is not a same-generation lane-pair publication gate or a mounted paint claim.

The new isolated native test constructs a real stepped WorldManifestCursor and real UiDocumentTree, exercises incomplete and stale birth, denied grant, wrong-order donor, ordered admission, hash verification and retirement. It is authored and unrun. Rustfmt parsed the wrapper and test in run 20261212T161900319Z-15813-7bft6x. A Node Buffer extent/FNV oracle passed in run 20261212T161924216Z-16156-cyamf6.

The centrally managed scoped native run 20261212T162042316Z-17339-ww3ctr passed all eight tests, including the actual stepped-manifest binding test, after replacing two unsupported Component clone calls with fresh construction.
