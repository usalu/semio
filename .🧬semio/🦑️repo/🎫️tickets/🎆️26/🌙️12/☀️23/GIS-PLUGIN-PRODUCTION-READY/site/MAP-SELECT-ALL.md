# Large map selection

Select All generated a selection JSON larger than the fixed 32 KiB scene spine. Tiled-map scenes now carry the complete selection as a separate required retained lane, matching the map descriptor lane; editor and viewer group selected IDs using indexed membership. The neutral scene-lane fixture covers the contract and Rust round-trip, and the TypeScript test checks 4,305 ids, missing and cleared lanes with SQLite JSON as oracle.

The focused Bun test passed (1 test, 6 assertions). The Rust scene-plane tests were queued but cancelled after Cargo began fetching 730 missing crates, to avoid competing with the managed GIS release build. End-to-end and Rust results remain pending.

## Mixed overlay selection

Audit found that both native and React map sessions previously highlighted only the first selected granularity, although the scene carried all selected IDs. `MapHost::sync_interaction_json` now collects all pickable overlay groups, retains the original first-selected hover rule, and replaces all groups on each sync. React forwards the complete scene selection and hover to the revised two-argument WASM entry point. The TS bundle and `semio-framework-surface-component` must be built and delivered together. A neutral mixed-layer fixture is asserted by Rust and independently checked by SQLite JSON (Bun: 1 pass). The React component test could not load due to missing unrelated `🔪️solid-cut/🧩️placed/exact-progress.ts`; Rust and browser verification remain pending. No release, Vite, or browser run was started.

The obsolete single-granularity host entry has no production MapHost callers and is now test-only, delegating to the full JSON sync. This removes its 13 active production lines; the exact release unit count needs confirmation by the managed renderer retry. `repo limits` instead reports the larger host-test unit at 5,733 lines. The focused React forwarding test passes under Bun (1 test, 2 assertions); the full Vitest suite cannot be judged under Bun because its timer and stub APIs differ. The canonical test-file run was cancelled while waiting for capacity.
