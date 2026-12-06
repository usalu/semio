# Rust control plane progress, December 6

## Delivered and measured

The Rust gate can hold additional paid compiler memory and withdraw a queued request. One real macOS integration test exercised the TypeScript broker, Rust capacity worker, native compiler wrapper, pinned rustc and a descendant. The ledger charged 3,968 MiB. After interrupt, the test deliberately held the compiler alive for 200 ms and observed the worker and charge stay live. Stopping the compiler tree and settling the owner then cleared the grant and queue. This fixture uses a parentless ledger and a controlled 128 MiB starting allowance. A separate physical test covers an actual unscoped parent. Earlier binaries retired capacity prematurely or left compiler descendants running after broker disconnect. [Physical compiler test](verify-compiler-growth-physical.py) · [Native growth proof](supplemental-growth-custody.md) · [Broker integration](native-supplemental-typescript-verification.md)

The final wrapper also stopped a real rustc → clang → ld tree after a broker disconnect. A normal compile returned a runnable binary and one completion record. The native tool launch and Cargo pin fixes passed six cold Python/Go scenarios and fourteen Cargo selection scenarios. Dashboard archive navigation passed twelve runs per language. The worst measured navigation was 23.55 ms. First interactive frame reached 530.42 ms under shared load. [Tool startup](runtime-independent-tools-proof.md) · [Cargo selection](tool-pin-toml.md) · [Dashboard qualification](dashboard-release-latency-qualification.md)

## Delivery forecast

The next milestone is to recheck source budgets and qualify one immutable release candidate across platforms. A prior optimized macOS build took 14m38s once admitted. Allow roughly 20–40 minutes after source capture and admission for a comparable macOS build plus focused smoke checks. That is a planning estimate. The earlier optimized macOS and Linux builds and cross-linked Windows binary predate the latest changes. Live Windows interaction still requires a worker. Scoped-parent growth, applying growth to running native owners, default-ledger handover and remaining TypeScript routes prevent a credible end-to-end completion date. [Release evidence](release-99f-source-and-platform-qualification.md)

## Resource use and bottlenecks

At sampling, all four agent slots were assigned to coordination, implementation and independent verification. The 10-core, 16 GiB host showed 1-minute load 6.39, with 2.97 GB filesystem space available. Load includes other work and is not a CPU utilization percentage. The managed Rust image reported approximately 317 MiB free against a 3 GiB floor. Linux guest admission was waiting on disk while independent checks continued. A signed Windows peer search found no available worker. [Platform evidence](release-99f-source-and-platform-qualification.md)

## Development speed

1. Record cold process start, first usable frame and warm command latency separately for each immutable candidate, with p50/p95 and sample counts. This makes a slow initial frame independently actionable.
2. Give each operation one schema, one Rust owner and one shared corpus consumed by CLI, MCP and TUI tests. Use independent reference implementations for outputs and real OS processes for lifetime assertions.
3. Keep target-specific incremental caches keyed by compiler and lockfile. Schedule by the volumes and memory a job actually writes or reserves. Record queue wait separately from build and test time. A guest with ticket-local outputs should declare those paths explicitly.
4. Build each candidate once per target. Bind the executable hash and first-party source manifest to its smoke, latency and process-lifetime receipts. A cross-linked Windows executable needs its own runtime receipt.
5. Keep the interactive loop independent of cold tool provisioning, source indexing and archive loading. Drive focused tests from affected dependency owners, then run the broader platform gates against the captured candidate.
