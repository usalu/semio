# Curve fill and accepted placements

Nest2D Fill Remaining now starts a dedicated progressive curve run. It holds compatible accepted transforms fixed, gives authored pins precedence, and places remaining elements in the open portions of the current target. The compatible accepted placements appear immediately in the preview while authored-order results continue to accumulate for publication. The temporary holds do not become authored pins.

The mounted solver refreshes its warm inputs when the plan or accepted result changes. Revalidation checks that the proposed result preserves compatible anchors from the current accepted layout before allowing publication. A curve fill started without a target curve raises a diagnostic.

Nest3D now distinguishes a committed copy omitted by the active proposal from a copy that is genuinely waiting for placement. Spatial preparation also indexes fixed-copy membership during lane setup to avoid scanning the full fixed set for each queued instance.

## Verification

The standalone harness executed the actual curve solve and acceptance helpers against the real linear engine. Extending the fixture's target from 12 to 20 placed the missing element and kept both already accepted transforms unchanged. The warm preview included both anchors before any work and while the partial result was still incomplete. The check rejected a fill that moved anchors from a more recent accepted result and exercised authored-pin precedence. An independent SQLite check confirmed that the extended curve has a sufficient gap after the accepted intervals.

The spatial engine harness, curve command harness, Rust syntax and diff whitespace checks passed. Native publication, tool registration, mounted inspector, and browser behavior remain unverified. Sheet and spatial Fill Remaining still use synchronous editor commands.

The current free-disk sample was 6,266,015,744 bytes against the 8 GiB compiler gate. The fresh fleet scheduler status request returned HTTP 401. The Pages worktree was clean during this pass and no current-source build was staged.
