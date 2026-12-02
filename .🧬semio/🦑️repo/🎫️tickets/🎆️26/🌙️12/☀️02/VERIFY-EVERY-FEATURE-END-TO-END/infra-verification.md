# Repository Verification Preflight

On 2026-12-02, the initially connected repo MCP exposed goal and ticket management but no graph or test operations; its `repo://goals` response was empty. A separately scoped server was subsequently available to the parent agent.

`repo show projects --lang=en` was admitted after approximately 26 seconds and reached `source.served`, but did not return a graph. It reported waiting for a shared lease on `native-fixed-image:C:\semio\.cache\b\d`, held by PID 16656, `tools setup all`, session `c238bb5b0306.d`, for approximately 9,307 seconds. Windows identified PID 16656 as a live Bun process started on 2026-12-01 at 21:45:51. The command also reported repeated conflicts reading the host-capacity grants directory. The process was not terminated because it belongs to the shared fleet.

`repo graph --lang=en` entered source admission; it was cancelled to reduce duplicate work while the project query continued. `repo test-file --lang=en -- '🌎️hub/🧪️tests/🚪️io-matrix/🧪️route.test.ts'` began capturing its persistent source snapshot and did not complete during the observation. It too was cancelled. No test result or project graph was obtained.

The observed lease contention establishes a verification blocker, but does not establish a graph implementation defect. Once the owner of the setup operation resolves its lease, rerun `repo show projects --lang=en` and the scoped `repo test-file` command above. If the lease persists unexpectedly, investigate setup progress and the existing graph-stall tests under `🏗️build/🌐️remote-execution/🛰️sidecar/🧪️tests/🕸️graph/🔬️stall` before changing the lease protocol.

The canonical Print and Studio commands subsequently exposed a separate retirement-request validation defect. See [Windows retirement identity verification](retirement-identity-verification.md) for the correction and independent tests. `repo doctor --only=storage,leases,graph --lang=en` also confirmed no published project graph generation, approximately 1% drive space free, four long-lived leases held by the setup process, and lock order diagnostics. A later Windows process measurement confirmed that PID 16656 gained CPU time and changed its working set, so its long lease alone did not establish that it was abandoned.

The pinned Windows nightly separately compiled and ran the same small Rust program with the default MSVC linker and with `rust-lld`. Both exited zero. This verifies toolchain startup and a small executable link during the same investigation in which the large Print and WFC links stalled.

The native deferred-retirement regression built its dependencies and reached the companion test link. The MSVC linker then held stable read and write counts across several minutes. Its response file was retained, and the owning session was stopped to recover host capacity. The test binary produced no assertions. See [owner-facts scratch storage](owner-facts-storage.md) for the loss and recovery of temporary drive space.
