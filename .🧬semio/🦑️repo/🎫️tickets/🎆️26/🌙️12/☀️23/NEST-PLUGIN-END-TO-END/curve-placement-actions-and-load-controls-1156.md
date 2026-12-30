# Curve placement actions and spatial loading controls

In Nest2D curve mode, Fill Remaining calls the existing progressive curve solver. It leaves an in-progress run or a complete accepted layout in place. Sheet placement reports that it requires sheet mode. Duplicate copies the selected curve elements in a single guarded plan edit, preserves their geometry, and gives each new copy an unused index without copying the original pin.

The curve fill path uses the normal curve solve and acceptance workflow. For an incomplete accepted layout it can recalculate unpinned positions. A fill that incrementally holds all accepted positions is still outstanding. Sheet and spatial Fill Remaining still use synchronous editor commands.

Nest3D load-step controls remain available during target and copy selection and provide previous, next and show-all actions. Spatial preparation now replays one warm body per lane per step through the existing load logic. Work inside one body replay, including contacts against preceding bodies, can still be synchronous.

## Verification

The standalone harness exercised the actual curve routing and duplication helpers through typed boundary adapters and placed the resulting elements with the real linear solver. SQLite independently checked vacant copy IDs. The linear inventory and spatial harnesses passed. Rust syntax and diff whitespace checks passed. The native action, mounted inspector, and browser layout checks remain pending.

The local disk sample recorded 6,182,182,912 free bytes against the 8 GiB compiler gate. The target Pages worktree was clean during this pass. No fresh native or browser build or Pages artifact was produced.
