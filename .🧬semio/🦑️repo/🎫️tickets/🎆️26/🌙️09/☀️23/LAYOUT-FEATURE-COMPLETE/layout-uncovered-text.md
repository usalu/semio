# Layout missing-glyph preflight

The text preflight emits one notice per story, keeps the first placement for navigation, and names the first 32 distinct Unicode scalars in encounter order. The previous loop scanned all accumulated notices for each unavailable glyph. It also recounted each notice's characters inside the cluster loop and continued scanning the cluster after meeting the limit.

The run now indexes each story by its notice position. An existing story lookup borrows the identifier, and the notice vector retains encounter order. The run stops traversing a cluster once the notice reaches the limit.

The neutral `uncovered.json` fixture tests distinct Unicode scalars, first-placement navigation, ordered notices, and the capacity limit. The `layout-uncovered-text.mjs` witness compiles the authored Rust function and independently evaluates fixture results with SQLite. The prior Rust function performed 16,777,216 story comparisons across 8,192 clusters in 4,096 stories during the red run `20261228T083717579Z-69343-qrlsqi`. The updated function performed one story lookup per cluster during the green run `20261228T083758243Z-71207-b3zqmo`. A Rust unit test runs the fixture through the same function in the engine suite. The mounted engine suite remains pending.
