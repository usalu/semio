# R28 Connected Release Retry Audit

R27 activated Space, Stdio and PDF in 🗑️generated/s-local-7PvroK. A read-only fingerprint comparison on December 4 found its PDF module matches all files in 🗑️generated/transpile-export-command-gBLwbW/verified-components.json. The frozen source .cache/s/f7e6222e6d6b exists. R27 compiler output referenced the release lane .cache/b/r/m/u/l/qa62496/t-ce555540 and compiled units under qa62496/release/build; bounded filesystem inspection now finds the entire qa62496 lane absent. Do not set CARGO_TARGET_DIR to that retired path or claim those exact lane artifacts are still present. Normal managed unit-cache hits remain possible but must be observed.

From the repository root, the minimal supported full connected retry using the retained source cut and existing activation is:

```sh
PDF_CONNECTED_COMPONENT_PROOF="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated/transpile-export-command-gBLwbW/verified-components.json" \
PDF_CONNECTED_REUSE_ACTIVATION_ROOT="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated/s-local-7PvroK" \
PDF_CONNECTED_SOURCE_ROOT="$PWD/.cache/s/f7e6222e6d6b" \
SEMIO_BUILD_MODE=release SEMIO_REPO_SEAL=live SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_SOURCE_SNAPSHOT_MODE=on SEMIO_CACHE_BUDGET_BYTES=120GiB \
repo --tool=semio exec --projects=os-hub -- repo ../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/connected-pdf-owner.ts run
```

This invokes repository-owned release authority, checks the PDF fingerprint, builds and verifies the MCP and Hub under retained source custody, materializes and publishes the trusted stdio, stdio-pdf, gis and space release catalog, and runs the complete connected journey within the retained Hub task. It does not repeat WASM prototype activation or use --auth-only. Publication must still pass actual source-origin checks; a retained source path alone does not establish current live closure freshness. Keep all connected tests and subsequent official/connected acceptance joins; success is not established by starting the owner or a compiler artifact row.

R27 final MCP compiler invocation exited 75 at the real physical headroom gate, before its final link. The reported approximately 6554 MiB physical requirement is not a reservation to bypass; retry only when managed admission can genuinely grant it, respecting the existing owner and avoiding overlapping Cargo or browser work. This command was inspected, not executed in this audit.

The retained source cut is immutable f7e6222e6d6b5a4fe531e72ffc1f7e9726161be70771625d4001e282ced21710. A successful journey on it proves that cut, subject to publication checks; it does not prove subsequent live framework wording or behavior. If the goal requires latest live framework changes, request a fresh source capture through the managed producer instead of asserting f7e proves them. This can change cache keys and require compilation; do not combine PDF_CONNECTED_SNAPSHOT_SOURCES=1 with PDF_CONNECTED_SOURCE_ROOT, which the owner explicitly rejects.
