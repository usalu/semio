# WFC deployment audit

The existing `/Users/ueli/Documents/wfc.semio-tech.com` checkout contains only `README.md` and `CNAME`; its CNAME is `wfc.semio-tech.com`. It has no built site or workflow.

The `static-site` execution module accepts `static-site wfc <built distribution> <checkout> [--dry-run]`, then packs and publishes the result. It does not execute Git. The packer requires `index.html` and at least one module script, injects boot and routes, gzip-compresses and splits WASM above 20 MiB, and assembles license notices from registered runtime packages. The publisher creates metadata and validates the output.

The repository graph was initially unavailable because the sealed graph partition was missing. A standalone WFC target is being added by the coordinator. No independent graph-free build route was verified. No build was run during this audit.

## Site executor distinction

Restored WFC entry in `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json`; a lightweight static-site metadata check passed (run `20261227T010249789Z-66504-7oj7hm`). This registry belongs to the alternate static-site executor. The canonical `🧑‍💻dev/🌐️site/📜️script.ts` publish/promote CLI reads the dev contribution site declaration instead; it does not depend on that registry. Publish checks exact editor variant agreement, and promote consumes the accepted candidate receipt SHA-256. Neither command commits or pushes.
