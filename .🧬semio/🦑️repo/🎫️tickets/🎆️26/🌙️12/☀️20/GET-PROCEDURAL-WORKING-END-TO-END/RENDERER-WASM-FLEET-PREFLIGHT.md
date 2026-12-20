# Renderer WASM fleet preflight

Read-only preflight on 2026-12-20. No producer, browser or service was started. Local repo show project --graph-policy=current refused all three queries because the sealed graph's rust partition image is missing; a fresh graph was not requested.

The OS Vite engine catalogue and prototype producer fixture name these normal producer tasks:
- @semio-tech/framework-surface-rs:wasm — owner 🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust; package framework_surface.js, framework_surface.d.ts, framework_surface_bg.wasm and framework_surface_bg.wasm.d.ts; prototype receipt points at .cache/b/p/m/browser/prototype/wasm-packages/c31d3002bfa916304f57c297.
- @semio-tech/framework-editor-rs:wasm — owner 🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust; equivalent framework_editor files; prototype receipt points at .cache/b/p/m/browser/prototype/wasm-packages/901f7777ac37d0b41cc143fe.
- @semio-tech/framework-os-node-graph-rs:wasm — owner 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust; equivalent framework_os_node_graph files; prototype receipt points at .cache/b/p/m/browser/prototype/wasm-packages/0eac234ec2c308c96333b196.

The actual package names include the framework- prefix. All three checked-in receipt files exist, but all three local package directories were absent at observation time; receipt existence alone is not a publication or source-freshness proof. The producer uses admitted wasm-pack web builds and a scoped package consumer. The renderer selection also names semio-os-infinite:fonts.

The remote operation catalogue permits these exact tasks as named fleet runs, conditional on worker readiness, verified source/replica and normal resource admission:

    repo fleet run --on=g1-m03 run '@semio-tech/framework-surface-rs:wasm' --configuration=prototype
    repo fleet run --on=g1-m03 run '@semio-tech/framework-editor-rs:wasm' --configuration=prototype
    repo fleet run --on=g1-m03 run '@semio-tech/framework-os-node-graph-rs:wasm' --configuration=prototype

At the host status observation around 10:20 UTC g1-m03 was busy/refusing admission for headroom, with 7027 MB available and zero running REAPI tasks. The subsequent worker status said its worker heartbeat was ready, but that is not capacity or replica freshness approval.

A fleet run of the task executes on the selected worker; the run operation has no declared artifact-output or generation-adoption contract. More specifically, Nx remote-guard policy explicitly guards wasm until a two-checkout byte-identity proof exists; task finish skips fleet receipt-content publication for guarded targets. Therefore neither browser staging on this requester nor a shared Nx receipt/content-cache warmup is established by a remote success. Do not copy worker outputs or forge receipts. The separate fleet cargo build --output transport validates returned digests but returns only raw .wasm compiler artifacts; it does not supply the wasm-bindgen JS, declarations or complete owned package/receipt, so it is not sufficient for browser staging.

The normal local owner route remains repo run '<target>:wasm' --configuration=prototype; it may build or restore only under the selected backend's current graph, source, cache and store-receipt checks. A successful remote task cannot be assumed to turn this local route into a cache hit while the guard is active. Verify a fresh matching receipt and owned package contents through the normal build/activation path before starting the browser.

## Remote policy schema preflight

Two browser-prerequisite dispatches failed because policy code reads absent `dedicatedCommandTokens`. g1-m03 peer schema receipt `20261220T110209823Z-76073-9plvvz` SHA-256 `daba0a4c290aec994fdc62cab9cba19dd64cf4d43d62b08bb54336ddc221eded` supplies `["test-rust"]`, requires it in Policy and specifies unique nonempty valid command tokens. Peer policy TypeScript is byte-identical to live. Generic remote table and resolver both exclude any prefix or id containing a dedicated token; this preserves the separate test-rust transport authority. g1-m16 is older. No source was changed in this audit.

## Fleet parser policy reconciliation

The fleet parser test now asserts the declared unbound and dedicated token lists both contain `test-rust`. The independent Python oracle constructs its table from dedicated command tokens and rejects those tokens in both resolved prefixes and ids. Neutral shared vectors exercise a catalogued dedicated subcommand plus forged prefix and id. Runtime policy and schema were untouched. Focused Bun suite `20261220T110519951Z-79361-39rhng` passed (1 test, 36 assertions), including the Python oracle.

## Browser support publication

`20261220T134112769Z-71859-dba2g4` exited 0 for `@semio-tech/framework-plugin-web:support`. The published `.🧾️store/support.json` passed repository `checkStoreReceiptFileV1` in digest mode (`20261220T135301412Z-94305-l65nyf`): valid, no findings. It covers prototype browser modules `🧵️shard` (2 files, 50,119 bytes, including shard-worker.js) and `🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim` (16 files, 106,770 bytes, including index, io, filesystem and clocks). This establishes receipt and content integrity, not a browser journey verdict.

## Current guard and package check

Read-only follow-up `20261220T151831831Z-5213-09jfyw` confirms all three previously recorded prototype renderer package directories remain absent. The current remote-guard schema still names `wasm`, machine-scopes Nx hashes and drops uploads pending two-checkout byte-identity proof. Thus a remote Rust check or raw Wasm compilation cannot by itself publish or restore the complete local wasm-bindgen JS/declarations/package receipt. No new supported fleet adoption path was established; local managed owner execution or an actually verified local receipt restore remains necessary. An independent dry-run cannot be promised not to delay the active canonical build because graph and resource admission may still contend; no task, build, graph or remote operation was started for this check.

## Grouped renderer run observation

Run 20261220T172645487Z-652-fyooyh progressed after the 160-second watchdog: native-cache-inputs ran, assets generated 303 outputs, and by 20261220T174231961Z-24084-0exp0s four of thirteen targets had executed or restored. PID 18220 had 2:40 CPU at 3:14 age; PID 18244 was its reaper (20261220T174147658Z-22944-7odwgx). This establishes progress, not a confirmed hang or a confirmed fleet wait. No cancellation or restart was made.

The current invocation parser accepts --offload=never for run-many and maps it to SEMIO_OFFLOAD, but no local-only restart was recommended on these observations; the setting would not establish that the current task is waiting on fleet or remove normal local capacity admission.
