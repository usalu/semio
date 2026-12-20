# Serve Queries Before Mesh Startup

The build-door policy now selects native serve list, status, wait and logs before mesh startup. These handlers read the selected checkout's machine-local service state. The public entrypoint checks repository consent before selecting a native local query. The code generator now rejects any pre-mesh query with a declared store requirement. Start and stop retain their command classification.

The language-neutral entrypoint fixture covers bare and build-prefixed serve arguments, language options and mutation exclusion. The door's schema and the SQLite comparison against the native route fixture passed two focused tests with 82 assertions.

The public-process fixture profiles all four query forms against an isolated checkout with no machine identity. On the active signed generation, the targeted list case reproduced the regression. Its trace included `mesh.ensure` before `cli.native.handler`, even though the query returned through Rust. The refreshed binary must pass the same fixture without the mesh phase. The old negative fixture case took about 20 ms including its harness work. A production timing comparison remains pending.

The active install captured its source before this policy change. The managed CLI test remains in the memory queue. [Install state](dec20-install-terminal.md)

The native query catalogue generator and the Fleet daemon changes both passed a Rust parser check. At 03:35 UTC the installer was still producing Cargo artifacts under its existing grant, and the installed pointer was unchanged.
