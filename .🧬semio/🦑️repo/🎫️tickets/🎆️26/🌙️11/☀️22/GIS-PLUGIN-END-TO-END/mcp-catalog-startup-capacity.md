# MCP Catalog Startup Capacity

Three MCP processes requested the 1792 MB generation stage for the same configured composition. The queue in `20261220T113600565Z-68312-gnkpx8` shows their requests, and process ancestry in `20261220T113739781Z-78622-5bjv5c` ties all three to `@semio-tech/s-dev-composition:generate`. The catalog receipt was current. Replaying it directly took about 4.2 seconds with 210 MB incremental resident memory in `20261220T113812083Z-82065-ag0b6o`.

The configured MCP provider now runs a separate, cancellable 512 MB catalog check. It reuses the publication only when the child confirms that the exact expected catalog root is current. The generation child still handles absent or stale output. The catalog check and generation use the same receipt and provider selection, with generation retaining its dependency preparation.

SQLite independently computes which configured requests qualify and which need the generation child. The expanded fixture failed before the production route in `20261220T114050056Z-99202-nadncv`. Ajv independently verified the catalog-check reply and generated-command tuple. The generated-stage test had imported two removed APIs. It now verifies the current scan route and result parser, including refusal of surplus command arguments and an invalid command verb. All nine focused tests passed with 70 assertions in `20261220T114433116Z-23900-dq8b58`.

A fresh MCP launch from the configured desktop provider requested the 512 MB stage. The exact request and its desktop-provider ancestry are recorded in `20261220T114518622Z-30202-4ffdbs` and `20261220T114527134Z-31194-w3lr65`. The explicit owned-child probe `20261220T114433224Z-23902-dmaj6p` is queued for its final live verdict.

The complete catalog and playground-stage suites passed 20 tests and 157 assertions in `20261220T115225534Z-84796-5g6uxj`. They exercise framed child failure, receipt routing, stage capacities, schema validation and generated-command parsing.

The managed check in `20261220T114433224Z-23902-dmaj6p` completed successfully. The worker admitted a 512 MB reservation and returned `current: true` for the expected checked-in GIS composition catalog. The queue priority change for this short probe was recorded in `20261220T115257642Z-88834-qubq2m` when the host had 1012 MB available above reservations. The catalog startup blocker was resolved.

### 12:37 UTC obsolete duplicate startups

The configured client using the catalog check remained active. Three earlier desktop processes had byte-identical launch arguments and were each still at a pre-initialization catalog request for 1,792 MB after 62 minutes. Each queued child had no grant, no result and no worker children. The newer exact configured process and the separate GIS smoke process were both retained. Normal termination was delivered to the three old parent processes in `20261220T123724813Z-10741-3rpjhg`; their waiters and reservations were absent from the follow-up in `20261220T123731289Z-11696-c9x3wl`.
