# Sealed startup comparison

Optional diagnostic for a finished candidate, independent of the required release gates. It serves the selected site with the existing loopback owner, verifies the complete site seal before and after the measurements, verifies each served core against the supplied authenticated proof, and runs the unchanged Chromium startup sweep in fresh browser sessions. At both checkpoints each expected proof pathname must have a successful, uncached worker GET. Query values are not retained, and this route-level check does not itself hash individual browser responses. The site seal and proof bind the served files; it is not a replacement for the existing browser core-delivery proof.

After the candidate is built and its seal/proof exist, run under a separately admitted browser lease:

`repo capacity run --memory=1400 -- repo tools exec --light bun -- <ticket>/sweep-sealed-startup.ts <generated/site> <generated/site-seal.json> <generated/coreproof.json> <fresh-output-name> [1-9]`

Paths must be within this ticket's generated directory. The default is three cold runs; each uses a fresh browser session. Results and child logs are written into the fresh output directory. Output contains the pre/post site seal identity, core proof digest, each raw journey digest, raw boot/open wire-byte and timing metrics, and signed deltas to the historical R5 route run. No thresholds are applied. The comparison's baseline explicitly records that the historical supplemental run was not individually rooted in a site-seal record; it must not be presented as an equivalently sealed sample. Network timings are local loopback observations and do not establish deployment latency or causality.

The nine neutral cases include a passing route and missing, failed, cached, wrong-owner, wrong-method, bad-status, dropped-observation and timing-regression cases. Node and independent Python/SQLite both passed all nine. TypeScript transpilation reported no diagnostics. No browser, compiler or release build was run for this diagnostic.
