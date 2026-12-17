# WGPU Bridge Snapshot Progress

The WGPU bridge codec now models `ShellState`, `ShellStatePatch`, and `Instances`, and its shared frame-corpus test covers all eleven outbound variants. An isolated native Rust harness included the actual codec and round-tripped every outbound row in the canonical JSON corpus successfully. The repo test-file operation remained pending during this verification.

This does not publish snapshots. The renderer authority is split among ChromeState, WindowState, ShellDockState, and DirectoryState; the typed shell schema contains a much larger semantic state. A full truthful mapping, revision tracking, reconnect publication and live instance extraction still need implementation. Default-filling unprojected values would misrepresent real shell state. App commands remain explicitly refused.

## Observed WGPU State

The bridge publishes a bounded observed JSON snapshot after welcome and whenever the committed dock, focused window, middle-anchor panel state or active utilities change. It tracks a monotonic revision, deduplicates unchanged snapshots and clears publication state and stale queued snapshots on disconnect or reconfiguration. `observedWindows` carries committed dock window instance IDs and kind IDs, including regular and extra windows; the gateway reader change is owned by the parallel MCP UI task. Unobserved schema fields are omitted.

A small offline Rust harness compiled the actual bridge state and exercised change, deduplication and reconnect; a second test compiled the extracted production dock projection against minimal authority stubs and checked window identity, focus and panel path. Both passed. The repository test-file fleet request remained pending, and `repo cargo` refused the checkout due to a stale installed repo contract; the isolated native Cargo fallback did not run a full renderer build. Live gateway publication and full renderer integration remain unverified. Instance and artifact command routing remain unavailable.
