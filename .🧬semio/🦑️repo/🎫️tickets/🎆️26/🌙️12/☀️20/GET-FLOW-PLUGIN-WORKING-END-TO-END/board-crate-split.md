# 🎲️ Board crate without the 3D world (23 Dec 2026, 22:45)

**Problem.** Every Flow crate depended on the facade `semio-os-infinite`, which carries the whole 3D world and the terrain engine. Unfinished GIS work on another machine therefore stopped every native Flow build. `annotation_tidy` was also switched off for `wasm32-wasip2`, although Flow's guest uses it: the component build would have failed there.

**Change.** New crate `semio-os-infinite-board` (`♾️infinite/🎲️board/🦀️.rs`) holds the former board region of the facade plus `annotation_tidy`, on every target. `semio-os-infinite` re-exports it and adds `world`. The 27 Flow manifests name the board crate; no Rust source changed.

**Effect.** No Flow crate reaches the world, scene, interaction, host or terrain crates (checked over all manifests). 21 packages fewer in the locks of Flow, its extensions, Forms, Layout and Playbook. 49 locks updated.

**Status.** Not compiled yet.

## Replica on this machine
g1-m22 runs hours behind while a refactoring of import and export moves through all plugins, so half-delivered changes break manifests here. Tools: `missing-workspace-keys.py` (keys and crates that manifests name but this checkout lacks), `missing-modules.py`, `lock-keeper.sh`. Use `--fix` of the first only after comparing with the group server: a local edit is newer than the author's queued version and would replace it everywhere.

## Component build (24 Dec, 00:00)
- `repo run workspace:components` plans the whole graph first and failed after 1,730 s (`unfundable`) while the tree changed. `component-build.sh <log> <Cargo.toml> <package>...` compiles a component directly for `wasm32-wasip2`; the describe step still needs the planner.
- A stale lock file is refreshed with `repo cargo … -- update --workspace --offline --manifest-path <Cargo.toml>`: seconds, exact.
- Fixed on the way: `notices` missing in two initialisers of `ArtifactDownloadOutput` (`🎞️media`, Layout export).
