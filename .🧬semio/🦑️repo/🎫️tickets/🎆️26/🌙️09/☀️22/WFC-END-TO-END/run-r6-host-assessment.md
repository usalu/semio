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

## Grid2D Browser Staging Capacity

The active Grid2D launcher’s generated-input stage (PID 91346) requested 1792 MiB and remained queued behind older work. Its React path already selects the declared plugin and runtime closure, computes its Cargo manifest closure, and restricts generator checks to matching owned consumers; it does not use a stale warm guest. The stage request is fixed once submitted. Capacity status showed four separate `root:dev mcp stdio` service grants of 1024 MiB each; the root coordinator was informed so it can retire only its own redundant sessions if appropriate. No process, capacity policy or freshness gate was changed. A lighter isolated React scanner remains a possible follow-up, but would need real peak-memory and parity evidence before changing the grant.

## Scoped Native Feasibility

All five WFC artifacts have separate Cargo workspaces: WFC2D, WFC3D, Grid2D, Grid3D and bitmap. A scoped native selection can use repository Cargo ingress with the artifact workspace manifest and package selection; the prior test-rust attempt targeted the root workspace and did not find the WFC2D package. At the capacity snapshot, 2135 MiB headroom had already been provisionally allocated to earlier 512 and 1472 MiB requests, leaving 151 MiB, insufficient for another known native compiler grant. Existing scoped WFC2D and WFC3D runs and the Grid2D snapshot law remained queued; the only recorded compiler failures in the Grid2D session were exit-75 memory admission refusals for dependencies, followed by the broker’s warm retry. No current-source WFC native verdict is claimed.

## Single-Job Cargo Ingress

For the older running ingress, `repo cargo --store=shared --configuration=prototype -- check -j 1 --manifest-path <artifact>/Cargo.toml -p <crate> --lib` supplies one job to both the Cargo capacity request and the session jobserver preference. The `-j 1` must be on the Cargo side before any test-argument separator. This limits Cargo jobserver concurrency; it does not prescribe rustc’s own internal thread count. `CARGO_BUILD_JOBS=1` alone is not sufficient evidence for the session preference because that code reads explicit Cargo words.

The observed growth with outer `--parallelism=1` is an older ingress ordering bug: the session computed preferred jobs before the limit was injected into Cargo words. Current shared source normalizes/injects the limit before session creation and includes JSON-vector tests, but the active installed implementation may predate it. Avoid combining the outer flag and explicit `-j` with that older implementation because its unconditional insertion can duplicate the Cargo option. This is a source review only; no build was started.
