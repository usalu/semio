# Host headroom recovery

The managed prototype reached 705 compiled units before host swap exhaustion cancelled Cargo. Its sole compiler diagnostic was E0282 for the instance-app fault slot. The live source now annotates it as Option<Fault>.

The Rust image reclaim route returned resource busy for the mounted backing and issued no reclamation. The files below were redundant generated output from completed investigations. Ticket reports, individual test outcomes, the latest compiler logs, prerequisite custody, and stage artifacts were retained.

- `r78-describe-fail-1.log` (8762719 bytes)
- `r78-connected-fail-1755.log` (24043968 bytes)
- `r78-connected-fail-2.log` (24043968 bytes)
- `repo-install-r80-parking-import.log` (3483388 bytes)
- `repo-install-1220.log` (3356655 bytes)
- `repo-install-1145.log` (2847472 bytes)
- `repo-install-r80-consent-ready.log` (2914924 bytes)
- `repo-install-loop.log` (3439256 bytes)
- `fresh-local-error-1210/console-a11y-en-US.log` (29937396 bytes)
- `fresh-local-reserved-1210/console-a11y-en-US.log` (29737041 bytes)
- `fresh-local-raw-1210/console-a11y-en-US.log` (30204241 bytes)
- `fresh-local-correlation-1210/console-a11y-en-US.log` (30380900 bytes)
- `fresh-local-a11y-diagnostic-retry-1210/console-a11y-en-US.log` (29523047 bytes)

The dependency-image reclaim also returned `reclaim-failed` without altering its contents. The normal uv prune removed unreachable package objects and reported 1.7 GiB of cache entries. The content-addressed fleet spool is actively pinned by unsent units. See [the spool custody audit](📓️unit-spool-pin-audit.md).

The corrected foreground playground retry requested an existing 2,048 MiB interactive grant and queued behind host capacity accounting. The reserved fault, stage and custody contract checks passed nine tests and 63 assertions. The connected capture, overlay, catalog, compiler receipt and path checks passed another nine tests and 84 assertions. These checks do not constitute a linked browser product or a live connected run.

Disk relief also removed inactive Chrome and Firefox HTTP cache files older than one day. Both browsers were closed. No browser profile data was removed.

- Chrome HTTP cache removed 1684 old files (231739392 allocated bytes).
- Firefox HTTP cache removed 6118 old files (469946368 allocated bytes).

The 2,048 MiB request was interrupted with exit 130 after more than nine minutes without admission and before launching a compiler. The retry requests a 768 MiB initial interactive grant and can use existing per-unit capacity growth when admitted. The smaller request remained queued during the last host check. The repo fleet doctor could not connect to the cache health endpoint, so it assigned no worker.

The thumbnail change is Rust code that registers the selection domain for the thumbnail window. The staged descriptor consumes three PDF companion shards and their receipts. The audit found no supported way to splice a single new shard into the old aggregate. See [the scope audit](📓️selection-shard-scope-1210.md).

The managed 768 MiB request was admitted and ran source synchronization. It retired the unheld failed checkout and captured source `06d37e86ce0b70c6e9b5662b1e554a80db942fe81e2c353a6531becd2975e16f` with 178,268 files. An independent SHA-256 calculation over the captive instance-app source matched the live correction, `f9eb8e5877bd1f3f94ea2f1ff2a7680347805e4b5fc08d90085836bf75073db7`. The playground process holds the captured checkout.

The held guest run is `w3ovDDA`. It completed the framework kernel after per-unit memory growth reached 1,813 MiB. The latest inspected heartbeat at this update reported 558 compiled and 69 reused units, with no staged component yet. The Cargo JSON diagnostics inspected through that point contained no compiler errors.

The managed Cargo run exited 143 and the outer invocation exited 1 after the host cancelled it for swap exhaustion. It reached 607 compiled units on the last heartbeat and produced no final PDF Wasm or compiler error. The held cut includes four absolute generated-output links (listed below). The prepared replay path verifies strict contained links. This failed generation is released so a fresh clean cut can use the authored generated-output omission.

- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/📦️packages/🟦️typescript/dist`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/📦️packages/🟦️typescript/📤️dist/prototype`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/📦️packages/🟦️typescript/dist`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/📦️packages/🟦️typescript/📤️dist/prototype`

The managed source retirement returned true for the failed cleanly released checkout. Free space was 3.3 GiB immediately after retirement. The graph image refused in-place reclamation as a serving store, and the bounded post-Cargo Rust reclaim again reported its APFS device busy. The new prepared PDF route admits fresh React prototype cuts and exact future replay. See [source-cut admission and tests](📓️pdf-source-cut-admission.md). The new managed owner uses a 1,664 MiB initial grant and the normal fresh `--source-cut` entry. It will build or obtain the descriptor through the captured source.

The 1,280 MiB request never started the compiler and was interrupted with exit 130. The subsequent 768 MiB request queued at the outer scheduler while the earlier preview was active. The direct prepared repository command then started, verified the pinned Wasm tools, and exited 137 before producing a clean checkout, component, or new server. The closed-ticket output collector dry run found no eligible output. The fleet health retry still could not assign a worker.

The earlier preview was restored at http://127.0.0.1:52663/ and the last HTML probe returned 200. The updated editor's live browser reopen regression and the connected native peer and export journeys still require a successful build.
