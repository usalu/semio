# Canonical CAD Launcher Smoke

The server-only smoke invoked `repo run @semio-tech/framework-os-dev:dev-cad-react-prototype --exclude-dependencies` on an ephemeral loopback port. Its source receipt recorded live-tree digest `7f940362ec77`; the command reported that later shared-tree edits could affect the run.

The local 309,144,830-byte exported component hashes to `789ca984495d5cd63c217ae18bf53971a71ecbdc97bfeaf04e5aa37676b976f2`, matching the staged cached component receipt. This does not establish a served-byte verdict.

The canonical launcher never reached HTTP readiness within the script’s 360-second limit. After capacity admission it waited on the sole busy project graph slice worker, with one load ahead; at the deadline the graph wait had reached 301 seconds. The script terminated its process group, Repo reported cancellation and released leases, and a process check found no remaining smoke or target process. No browser or heavy build ran. The HTTP route, served receipt and transpiled-core digest checks remain unverified on this invocation.

## Scoped Recovery Inspection

The existing `--exclude-dependencies` already selects the single `@semio-tech/framework-os-dev` owner. Its graph selection nevertheless enters the shared resident slice pool. `--workers=off` changes action worker execution, not this pool; the top-level spelling was rejected by the installed launcher. A read-only `repo show project @semio-tech/framework-os-dev --graph-policy=current --lang=en --json` returned that this machine has no sealed generation for the project and advised a whole fresh graph read. No equivalent documented direct CAD server script was found in the package scripts; they route through Repo.

A subsequent read-only status showed one live resident plan and no computed plan; the graph slice worker held an exclusive graph scope in `repository:graph-cache-inventory`. Capacity reported a 1536 MiB graph-plan reservation with a 7172 MiB growth request waiting for headroom. Two process samples three seconds apart showed that worker CPU time increasing from 1:04.50 to 1:04.87 and RSS from 663,680 to 677,536 KiB. This proves it remained alive and performed some work during that interval, not that a receipt failed to retire or that it would complete. The inventory implementation recursively walks optional graph-cache entries, reporting and yielding every 64 entries (`🏗️build/📥️inputs/💾️storage/🟨️.mjs:57–61`). Further phase and capacity telemetry is needed to distinguish a slow inventory, storage wait, capacity wait or another stall.

A scoped Repo improvement candidate is to bound or decouple optional cache inventory from selected-owner graph admission and test cancellation and lease settlement while an unrelated inventory is busy. This is a proposed direction, not a proven code fix. No second server retry or shared-process intervention was made.
