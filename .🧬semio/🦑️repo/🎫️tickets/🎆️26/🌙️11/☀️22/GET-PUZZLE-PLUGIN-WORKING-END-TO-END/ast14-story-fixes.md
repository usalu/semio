# Puzzle story fixes (ast14)

State found: the four fixes were already in the tree; verified and tested here, no extra product edits needed.

1. Mesh urls: `puzzle/📖️stories/🧊️meshes/🟦️.ts` (pure grouping, resolver injected) used by the 3d-world and 5d-timeline stories with `storyMeshUrlV1` from `@semio-tech/assets/mesh/source-urls`; unresolved identities keep one neutral box. Test: `puzzle/🧪️tests/🧊️story-meshes/🟦️.ts` (bun, 4 pass).
2. Timeline avatar: wgpu `render_graph_timeline` loops over `column.authors` only; `paint_history_avatar` takes a real author, no "?" fallback. Rust test `graph_timeline_paints_no_avatar_for_a_checkpoint_without_authors` in `Scenes/🧪️tests/🔬️wgpu-graph-timeline/🦀️.rs`.
3. Names: `puzzle/📖️stories/🏷️part-names/🟦️.ts` `storyPartNameV1` (kind name, else part-2d text when kind is a bare uuid, else id); 5d story uses it. Test `puzzle/🧪️tests/🏷️story-part-names/🟦️.ts` (bun, 4 pass).
4. No WebGPU: `ShellHelpers/🏷️labels/🎮️gpu-unavailable/🟦️.ts` (typed `gpu.unavailable` fault, en+de text, classifier, probe); Board2dHost lifecycle classifies the create failure and renders `GpuUnavailableNotice`; World3dHost (3D and 5D) wraps its canvas in `ShellFaultBoundary`, which renders the translated notice with raw text as detail; no locale selected shows both languages. Test `ShellHelpers/🧪️tests/🎮️gpu-unavailable/🟦️.tsx` registered in the react vitest config (14 pass).

Verification: vitest via js13-vitest-renderer.sh (14 pass); bun tests via `repo tools exec --light bun -- test <abs path>` (8 pass); cargo result below.
Cargo: one run (scene-ink-tests, filter graph_timeline, 2500 MB) started via eng13-test-ret.sh; log 🗑️generated/ast14-cargo.log. At hand-back it still waited on the shared artifact-directory file lock (another cargo holds it); result not yet known. Check the last lines of the log for 'test result' and 'exit'.

## Follow-up
- Language-agnostic fixtures: `ShellHelpers/🧪️tests/🧫️fixtures/🎮️gpu-unavailable/🔣️.json` (classified/unclassified texts, probe kinds, en/de titles) read by the vitest (19 pass); `puzzle/🧪️tests/🧫️fixtures/🧊️story-meshes/🔣️.json` and `🏷️story-part-names/🔣️.json` read by the bun tests (9 pass). No Python oracle pattern exists next to these tests, so none was added.
- Cargo: first run was red (14 pass, 1 fail): the existing test `graph_timeline_paints_every_author_and_never_reuses_a_replaced_avatar_source` measured avatars with `control_height_small` while the layout uses `tree_row_height` (stale, unrelated to the empty-authors change). Fixed that line in `Scenes/🧪️tests/🔬️wgpu-graph-timeline/🦀️.rs`; second run (ast14-cargo2.log): 15 passed, 0 failed, incl. the new no-avatar test.
