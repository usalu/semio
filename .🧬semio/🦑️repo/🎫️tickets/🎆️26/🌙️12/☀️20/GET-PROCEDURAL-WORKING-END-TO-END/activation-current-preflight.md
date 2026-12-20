# Current activation preflight

After the products image was recreated, the existing fonts receipt names a missing `.cache/b/p/m/infinite/prototype/fonts` directory. The surface, editor and NodeGraph Wasm receipts each name missing package directories, and the support receipt names missing shard and Preview2 vendor directories (`20261220T165959280Z-39061-3bq1qc`, `20261220T170008960Z-39339-gwlh2o`). Earlier successful font/support digest checks described the old store and do not establish current payloads. Normal activation preparation must restore or rebuild these through the declared owners and verify their receipts.

A direct import of the activation execution module succeeded (`20261220T170022733Z-39738-zbyujn`); it did not invoke activation, validate dynamic paths, run a graph or check receipt freshness. No component or browser verdict is claimed.
