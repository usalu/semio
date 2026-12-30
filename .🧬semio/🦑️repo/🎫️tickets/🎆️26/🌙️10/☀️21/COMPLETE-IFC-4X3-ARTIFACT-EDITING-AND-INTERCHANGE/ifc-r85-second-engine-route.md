# IFC r85 second-engine route

The Pages checkout currently matches all eight records in its inventory. The inventory SHA-256 is `45e9bcf6ae96112f252afda255136b3cd21e855fc04fe0fdb7423f60bb9727ff`, the r85 digest in the milestone. This independent file check was made on 28 December; repeat it immediately before and after the browser session because the shared checkout can change.

## Lightweight route

Use the already installed Safari application and its system WebKit, through normal interactive UI, after the ongoing native graph build has released resources. This does not require WebDriver, remote automation, browser setting changes, installations, project changes, or a browser download. Serve the actual checkout over loopback HTTP so its worker and storage use the ordinary origin:

```sh
repo tools exec --light python -- -m http.server 8765 --bind 127.0.0.1 --directory /Users/ueli/Documents/ifc.semio-tech.com
```

If port 8765 is already occupied, choose a free port; do not test an unknown server. Open `http://127.0.0.1:8765/` in Safari. Select English, open the built-in sample, select entity 16, confirm its preview, change its Name, apply and export, then save and restore a local draft after reload. Check the exported STEP against the sample with exactly the Name replacement and reopen the output. Record Safari and macOS versions, date, exact inventory and per-file hashes before and after, actions, observed results and failures. Stop the loopback server and remove only generated downloads after retaining any required evidence in the ticket. Normal browsing may leave origin storage and browsing history; use a private window to limit persistence, and do not claim a clean test until behavior is observed. A native Safari pass is separate evidence from Playwright WebKit and does not establish Firefox compatibility.

The existing ticket-only `ifc-webkit-node-proof.mjs` automates a related edit/export/draft workflow with Playwright, but it does not itself pin inventory hashes and its file whitelist omits some release assets. It must not be reported as a successful r85 test without an actual run and verified served bytes. A manual Safari run is a candidate route, not a result; neither Safari launch nor the workflow was attempted in this audit while the graph build was active.

## Confirmed host limits

The milestone records WebKit launch failing before navigation with SIGBUS in remote-inspector initialization under both Bun and Node after r75. The browser cache currently lists Chromium and Firefox but no Playwright WebKit directory; this observation does not establish why the earlier launch failed. The draft report records Playwright Firefox 157 failing before page load because the host could not find its profile folder, including an explicit profile attempt. Neither failure proves an r85 application defect or a passing second-engine gate. Firefox remains unverified. No browser executable or installer was downloaded or changed during this audit.

The local HTTP test server started with the exact frozen r85 directory in `20261228T014526461Z-96845-kn8ew3`. Native Safari selection through desktop automation timed out after 30 seconds before a window or page was observed. The server was then stopped. This attempt adds launch evidence only.
