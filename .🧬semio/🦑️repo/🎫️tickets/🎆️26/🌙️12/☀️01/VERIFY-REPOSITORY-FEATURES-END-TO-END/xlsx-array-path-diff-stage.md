# Retained XML Path Diff Cursor

The ticket-local `xml-path-diff-cursor.rs` stages a reusable segment of XLSX forward diff construction at XML's `diff_at_path` seam. It nests actual XML diff types in the same reverse path order, retaining the already-built leaf and borrowing the immutable base-coordinate path. One turn consumes at most one work unit and one caller-supplied empty vector with capacity for at least one entry. The allocation must be obtained and accounted by the caller before the turn, including its actual capacity; the cursor does not enforce Store admission. Zero fuel leaves the cursor unchanged. Closing blocks further advancement and unwraps one owned layer per fueled release, returning its vector for separate retirement; the original leaf transfers only after all layers are removed. A completed diff transfers without copying.

`stage-xml-path-diff-cursor.py` targets the unique existing XML diff documentation anchor, and fails if it drifts. It writes only a requested staging path and never modifies product source. Parser validation checks syntax only; it is not type checking, parity, admission, or a mounted Store test.

This is a small construction primitive, not a bounded array decision. Leaf construction, namespace and formula copying, original worksheet restoration payload, post-forward address, calculation-property scan and composition, ownership/retirement of the leaf and borrowed path, error paths, central preflight, recalculation, history and publication remain unimplemented. A caller must keep the borrowed path stable, quote and retire every slot, and close on all refusal or cancellation paths; ordinary Rust drop of a populated cursor would recursively drop its nested diff. Integrating it requires source-level parity with `diff_at_path`, actual Store accounting and tests of cancellation, inverse identity and independent package output.

The unique anchor and staged Rust source parsed successfully with rustc's AST parser. This does not type-check the implementation.

### Isolated parity and retirement test

`audit-xml-path-diff-cursor.py` extracts the live XML model and diff declarations and exact `diff_at_path` body, omitting workspace-specific derive macros in the isolated compiler harness. It compiles the staged cursor with those data declarations. The neutral fixture `xml-path-diff-cases.json` covers root, worksheet data and a nested formula path, and the independent fast-xml-parser reader found the same addressed element in each case.

The Rust test passed. The staged cursor matched the cold diff for all fixture paths, kept the storage unchanged at zero fuel, refused an unfunded slot, and recovered every original wrapper allocation in reverse order when cancelled at every prefix. The test verifies ownership transfer and structural parity in isolation. Workspace derive integration, Store grant admission and mounted cancellation remain unverified.
