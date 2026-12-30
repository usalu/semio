# Native Wgpu typed publication custody

Each kernel turn now copies its exact typed result pages into the existing per-instance bounded publication inbox before creating acknowledgements. This covers command, action and background turns, including pages produced before a later exchange failure. Exchange outcomes retain their copy for direct settlement consumers. Background folding no longer enqueues the same pages a second time. Overflow retains the newest 256 pages and sets resync.

The native ProgramBridge publication exposes the shared page and token types, projects the retained pages and preserves the resync flag. Browser JSON publications initialize the native-only field empty. A neutral JSON fixture is consumed by focused inbox and public-projection Rust tests via serde_json. The inbox test covers exact token, lane, bytes and overflow; the public projection test covers exact pages and resync. Existing shell fixture publications were updated for the public fields.

Validation is incomplete: focused repo test-rust admission stayed queued and was cancelled; repo tools exec --light rustfmt was cancelled while waiting for machine memory admission (512 MB required, reported negative spare memory). No native test or Rust source syntax check completed. Blocker g1-m02-493 records the capacity issue. The operation-publication field addition has not been validated by a compiler. The picker, shell consumption, terminal witness and load/refresh join remain outside this slice.

Changed source: kernel-pool background settle, turn dispatch and module imports; kernel-protocol typed-result; ProgramBridge publication, entry and exports; shell time-travel publication fixtures; kernel-pool typed-page.json.
