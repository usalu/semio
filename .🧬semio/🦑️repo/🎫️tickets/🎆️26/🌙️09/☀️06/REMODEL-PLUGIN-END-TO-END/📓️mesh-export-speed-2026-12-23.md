# Mesh export speed, stall deadline and failure notices (a34d76, 2026-12-23)

## Causes (read from the code; nothing was timed in the browser)
1. `GlbCursor` handled one element or one output byte per call.
2. One `PollMediaExport` ran exactly one job step (4096 fuel), and the host waited 10 ms between polls.
3. The host took one 4 KiB page per round trip and waited 10 ms between pages (about 1,300 pages for 5 MB).
4. Running status carried `total_bytes: 0`, so the task showed `?`. Exports used the "Document import" lane.
5. The host deadline measured total time (300 s). A failed export of a retired owner showed nothing.

## Changes
- Mesh engine: one cursor turn fills its destination while funded; bytes do not depend on the turn split.
  `GlbSource::texture_run` lends texture bytes; `GlbCursor::total_bytes` gives the file size once the header exists.
- Plugin framework: `ArtifactOutputChunks::declare_total`, `ArtifactMediaExportPoll::Running.total_bytes`,
  a poll drives job steps for up to 50 ms. **Every plugin's export is affected**, not only remodel.
- Remodel mesh export: writes into the page directly, 262,144 fuel / 4 ms per step, progress at least every 64 KiB.
- Shell: deadline is 120 s without progress; pages are taken without a delay; cancel during delivery retires at once;
  failed and cancelled exports and failed imports show an en/de notice with "Try again" (it stays until closed);
  new task lane "Document export" / "Dokumentexport". Signed document archive read: 120 s per page, not in total.

## Verified
- `checked-media-export` 29/29 and `media-clipboard` 10/10 (vitest).
- `cargo check --lib --test editor` of the remodeling crate in `~/.rb/rm`.
- Remodel editor tests `mesh_` 10/10, including the export law with a cancel mid-way on a 96×96 grid.
- Mesh engine `stream::` 8/9, including "bulk turns write the bytes of single-byte turns" and
  "150,000 triangles in at most 6,000 page turns". One-line fix needed to compile them: `projection` is now
  `pub(super)` in `📝️text/🧵️polygon-source`.

## Not verified
- `empty_scene_matches_neutral_case_and_independent_gltf` fails: the gltf crate refuses the empty scene
  `scenes:[{}]` (missing `nodes`). The header writer was not changed; no earlier run of this test is known.
- No browser measurement, so the 5 s / 200 ms targets are not confirmed.
- TypeScript type check did not finish (first the disk was full, then a duplicate key in
  `🔌️plugin/🧷️companions/🥦️tests-05-5` `Cargo.toml`, not from this change).
- `agent-artifact-route` tests do not load: `📖️guest-calls/🟦️.ts` is missing (not from this change).
- OBJ/STL/PLY export and Export Snapshot writers were not changed; they gain only the multi-step poll.
- Export fixtures of other plugins that cancel after N polls may now complete earlier.
