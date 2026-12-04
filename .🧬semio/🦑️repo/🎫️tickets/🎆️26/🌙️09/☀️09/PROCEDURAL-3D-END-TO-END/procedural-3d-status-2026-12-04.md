# Procedural 3D status, December 4

## Dev launch

The canonical React dev command is running in scheduler job `procedural-3d-react-cut-native-16`. It has a 5,120 MB host grant and is preparing a source cut. The command has restarted after shared source edits. It has yet to publish a serving URL or a staged component. The earlier attempts proved the captured route can reach the native Flow driver and publish the browser support files.

## Fixes and verification

- Added the canonical prepared-source route for Generation3D React. It supports a one-component-at-a-time native build in canonical order and retains the issued source and emitter checks.
- Updated the exact Math and Hub Cargo lockfiles via their offline repository update commands. The updates selected zero new registry versions.
- Removed two confirmed dangling dependency publication links and reclaimed two retired snapshots and 7.85 GiB of isolated requester compiler intermediates. The requester’s final output directories were preserved. Current disk samples are above 60 GiB free.
- Connected scheduler limits to existing learned memory estimates. The scheduler and learning suites passed 41 tests with 335 assertions, and the normal CLI launched a child using an isolated queue.
- Distinguished stale preparation code from changing data. A real retry restarted itself after its resolver-lock implementation changed. The focused custody, subprocess wire and implementation-restart suites passed 15 tests.
- Restored the source-cut flag position check at the root request parser. All four route tests passed.

## Next milestones and timing

The next milestone is a staged Flow component. The React dev path also needs the other selected component receipts, a serving URL and both mounted browser probes. WGPU still needs a source-current Wasm publication and its mounted probes. Acceptance covers authored examples, geometry, interactions, history, Generate, Viewer, export, import and reload.

There is no reliable completion time. A prior cold Flow attempt compiled 1,053 units and then waited 45 minutes for final-link memory. An earlier WGPU Cargo run took roughly 173 minutes and consumed older source. Those measurements establish the scale of cold work. They do not predict the current cache reuse or the next successful link.

## Resource use

This host has 10 logical CPUs and 16 GB of RAM. Host pressure has returned to normal after earlier swap-heavy periods. The native retry uses one Cargo job because codegen and the final link need memory headroom. There is insufficient spare memory to run the guarded 6,144 MB WGPU job concurrently. Terra agents completed several implementations and audits. Further dispatch hit the usage limit. Fleet status last showed zero ready workers in an incomplete sample, so the retry is local.

## Development speed

The priorities are to reuse proved preparation outputs across workspaces, build from immutable source cuts with explicit producer identities, and reserve disk and link capacity before starting a large dependency build. A qualified fleet worker should publish source-bound results and receipt evidence. Keeping compiler lanes through recoverable stops and publishing lightweight scheduler and fleet telemetry would let the next agent distinguish progress from repeated preparation or a stranded process.

[Detailed acceptance evidence](📓️codex-acceptance-2026-12-03.md)

[Development-speed review](development-speed-review-2026-12-03.md)
