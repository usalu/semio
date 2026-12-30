# PSD native compiler ingress — 2026-12-28

The earlier PSD watcher used repo capacity run followed by node spawning Cargo directly. The updated compiler ingress requires repo cargo; that watcher was withdrawn before admission and exited 130. It never compiled the harness.

The supported repo cargo shared prototype route accepted the generated harness manifest but refused its offline test before compiling because the harness has no approved Cargo.lock and the automatic refresh would change registry packages. It requested an explicit update operation. A single supported repo cargo update --workspace --offline request is now waiting in repository admission; no Cargo child or compiler has started and no network was requested. The waiting tool cell is g96:273 (repo process 39714 at inspection).

The repository compiler store overrides CARGO_HOME with its own admitted home in compiler/🟦️.ts. The separate pinned registry supplied for the prior direct attempt therefore cannot simply be selected with an environment override. No supported offline registry-import operation has been established. An earlier managed attempt at the PSD artifact could not resolve serde offline; the current explicit update has not yet produced a result. The generated harness references live PSD, value and deflate source, and its own lockfile would remain under the ticket generated folder.

No B or frozen P files were edited and no second compiler request was started. Real-dependency compilation and the full codec tests remain unverified. If the offline update succeeds, run exactly one repo cargo shared prototype test of the same manifest with --offline and one job; otherwise the managed registry/lock admission is the blocker, not a reason to bypass compiler ingress.

The offline lock update subsequently timed out at the repo MCP 300-second deadline while waiting for admission. Process 39714 is no longer present, the generated Cargo.lock does not exist, and no PSD request remains running. The supported test route has not compiled the harness; managed registry seeding and lock admission remain unverified.
