# Dashboard Task Delivery and Fleet Monitoring

The terminal surface already used the Rust command registry, a daemon-managed task session, and asynchronous inventory and fleet readers. The work focused on the connection between those components.

## Task delivery

- Selecting a task with the same resolved invocation focuses its existing live or pending window.
- Task resolution uses the terminal's registry in memory. The repo run gate selects the current build graph and checks source freshness, so pressing Enter no longer scans graph-defining manifests on the terminal thread.
- Starts queued while the connection recovers remain cancellable. The terminal waits for daemon replay before sending them. A sent request is confirmed by a daemon session record. When recovery omits that record, the dashboard marks the unconfirmed request interrupted.
- A group rejected before registration reports the primary session ID so its optimistic window can show the refusal. The daemon checks the session capacity for all primary and secondary members before registering any of them.

## Fleet and terminal responsiveness

- A connection loss or an ended watch clears the snapshot. The dashboard subscribes again after reconnect and accepts snapshots that match its watched range, origin, and column count. An empty drill-down identifies the requested origin so it cannot be confused with an empty overview or another drill-down. Both fleet views show when the shared store is unavailable.
- The drill-down JSON and terminal fixtures include the existing diagnostic groups for skipped cache sharing and declined offload.
- The terminal applies pending events and effects and presents due frames before waiting. A completed connection attempt wakes the terminal. The transport delivers buffered messages before attempting another read and wakes the terminal when a full receive batch may have left more work.

## Docking checks

The four docking failures came from obsolete test coordinates. The test pointer started on the tab's wall, which can overlap the shared splitter. The preview assertion also assumed a three-row tab crossing the window frame. Tabs now occupy one interior row. The dashboard laws drive the visible grip exposed by the window chip geometry, verify that it receives the pointer, and compare the preview's bounds and glyphs with the committed tab. The runtime correctly handled every tested corner and split with those coordinates.

## Verification

The noninteractive Rust laws use a portable delivery fixture to pin launch outcomes, fleet recovery in English and German, and the order of terminal operations. The TypeScript control-plane tests use Ajv against the same delivery event names and the daemon protocol schema. The daemon integration test sends a launch with an invalid dependency budget through the real connection and checks that the primary session ID is returned and no sessions are registered.

- Daemon Rust suite passed 64 tests. Fleet Rust suite passed 19 tests with one live-store check ignored.
- The full terminal suite passed all 111 tests with one live-store check ignored. The independent TypeScript docking suite passed all four tests.
- The TypeScript control-plane suite passed 13 tests and 277 assertions. Repository admission stalled on machine capacity, so verification used the pinned Rust nightly and Bun directly.
