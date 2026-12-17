# Guest Remote Capacity Audit

Read-only repo MCP status reports no ready or idle fleet worker: one working (g1-m11, 16 GB), eleven silent, six offline, one absent. The 64 GB Windows g1-m05 is offline. The remote execution capability probe returns Unauthorized, so the configured remote executor is not presently proven usable. The remote cache is reachable and authorized, but its aggregate status does not establish a matching raw Wasm dependency or a current guest artifact. A cache entry cannot be substituted without matching its complete build key and current source.

Repo's documented Cargo ingress supports shared/isolated stores and fresh-lane probes (the latter still consults local and fleet unit caches); --offload applies to test and lint, not Cargo build. A fresh probe would itself launch a build, so none was launched. Fleet run exposes a fixed catalog of operations and no arbitrary remote Cargo build in the available MCP tools. Repo stage cargo uses the same local capacity gate and is not a remote escape.

Current capacity status reports roughly 8,065 MB available against a 3,276 MB floor, with a 5,307 MB growth request waiting. The running React server and current work were preserved; no floor bypass or destructive cleanup was attempted. Status is a point-in-time observation.
