# Fresh connected fleet preflight

`run-fresh` captures and holds a new checkout through the entire journey. MCP and Hub each require a successful captured compiler observation and match the actual executable digest, length and permissions to their published output. The retained catalog verifies compiler packet working directories and inputs against that exact cut, then publishes under the held owner before the browser runs. The separate PDF browser proof is compared with the connected activation; it is not represented as the same source cut.

The native offload parser accepts `distribute`, `finals`, `pin:<origin>` and `never`. `auto` is not a recognized native Cargo setting; it silently falls back to the policy default. `distribute` is the explicit fleet candidate, using content-digested action inputs and compatible platform/toolchain selection, with policy fallback/refusal for unavailable or unsuitable workers. The fresh owner does not prohibit offload. This code inspection does not prove that the current fleet, a final link, or the end-to-end connected run will succeed remotely.

The managed unit cache can use the configured remote tier when `SEMIO_UNIT_CACHE_REMOTE=off` is not set; its client verifies returned blob length and SHA-256, and the signed request path is selected by `SEMIO_REMOTE_CACHE_SIGNED=1` when configured. Credential availability, cache hits, and successful signed use for this journey have not been established. Owner observation and source checks still apply; a cache hit alone is not a connected proof.

A candidate invocation once the matching activation is ready is:

```sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"
PDF_CONNECTED_COMPONENT_PROOF="$PROOF" SEMIO_BUILD_MODE=release SEMIO_REPO_SEAL=sealed SEMIO_OFFLOAD=distribute \
repo --tool=semio exec --projects=os-hub -- repo "$T/connected-pdf-owner.ts" run-fresh
```

This does not force signed cache or override its configured access. The earlier retained release audit found old physical Hub/MCP publications, but no complete retained source, executable observation and trusted catalog binding accepted by this owner. A fresh run captures a new cut and cannot assume an old publication is valid for it; no current all-in-one retained release was established in this read-only pass. No compiler, host or browser was launched.
