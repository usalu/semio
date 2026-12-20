# WFC Host Assessment

The WFC hub composition registers all five artifacts, activation kinds, mutation rosters, routed inference services, and ActionBus factories. Its component exports the composition. The WFC development variant selects the five explicit variants and composes the catalog. Existing surface tests check editor and viewer registrations, examples, routes, and factory identities.

The real MCP client end-to-end journey pins a bitmap inference and validates its output. Started `repo tools exec bun -- ✏️s/🧑‍💻dev/📜️script.ts mcp-client-e2e`; machine capacity prevented admission. Blocker: g1-m20-228. No host files were changed.

## Browser Projection Observer

The WFC 3D status serializes numeric `solved` and `cells` alongside localized messages. The browser observer previously parsed only English plural text, so German, singular, and empty-slot cases could not be observed. It now reads the numeric contract for both 3D variants. The input check exercises all rows of the existing WFC 3D neutral status fixture in English and German and rejects an invalid shape. It failed before the helper was introduced and passed afterward via `repo tools exec --light bun -- …/wfc-browser-check.ts`. This verifies the observer and input contracts, not actual browser execution.

## WFC2D And Grid2D Native Parity

WFC2D TypeScript mutation diffs preserve solver settings; ChangeSolver validation, sparse diff and inverse now replay the native JSON vectors. The schema fixture decoder reads solver settings. Six targeted Bun suites passed 148 tests, including all solver vectors and SQLite example round trips. The independent Python partial-tick oracle passed after its stale fixture path was corrected.

WFC2D native aggregate, schema, catalog, editor, text and original binary receiver include ChangeSolver. Three existing native solver-vector modules and the drag-tool tests were mounted in the downstream root test crate to keep both source limits under budget; `repo limits` reported 3876/4000 for v1 and 3745/4000 for mutations. Native test-rust and TypeScript typecheck requests timed out after 300 seconds without a verdict.

Grid2D snapshot solver definitions and default field were restored from repository history. Tile symmetry, sparse patch, text and binary tile receiver, editor commands, mutation text/binary wiring and protocol tags were added. Both interactive and headless solve use persisted solver settings and incrementally expand shared symmetry transforms, scanning one existing authored rule per preparation turn to preserve explicit rules without extra retained allocations. This scan can be quadratic at the admitted maximum of 262144 rules. A native symmetry law covers shared invariance and explicit rule priority. `repo limits` reported zero Grid2D overages. These native changes have not been compiled or run; no native, browser or live solve pass is claimed.

Headless inference no longer invokes eager derived-rule expansion: both inference and interactive preparation share the engine-based symmetry direction calculation and use a scalar cursor to scan one authored rule per turn. The helper is retained for small unit tests. The standalone Rust selection was resubmitted after test modules moved; its result is pending.

## Grid2D Rule Precedence

Headless and interactive bounded scans now honor the tiny snapshot expansion helper: authored directions take precedence, followed by the first derived rule in authored order, including a denial. The shared predicate checks one authored rule per turn; transformed directions are deduplicated without allocation. A focused native law compares scan precedence with the snapshot expansion for conflicting derived rules and checks unique directions. The worst case remains quadratic without a funded and explicitly retired index. `repo test-rust` session 15977 started against promoted snapshot 209908f6b53b, which predates the new law; no current native pass is claimed.
