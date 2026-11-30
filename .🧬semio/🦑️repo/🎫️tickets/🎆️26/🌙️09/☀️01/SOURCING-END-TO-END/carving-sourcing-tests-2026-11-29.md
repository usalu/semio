# 📏 Carving Sourcing Test Units 2026-11-29

## Root cause
The host warden (`~/Library/Caches/semio/host-capacity/warden/warden.log`) reported and cancelled native test-unit rustc of the sourcing curation crates above their library ceiling (1536 MB) because they were not on `unitCeiling.carving`, and it logged budget overruns for `history_conflicts` (peak 2023 vs budget 1885) and `history_inputs` (peak 1818 vs budget 1704). Peaks are the maximum over all warden lines of the crate (library, final, or budget kind).

## Entries (`unitCeiling.carving`, schema `🧬️schema/🔣️.json`)
Budget = ceil(measured x 1.1), integer arithmetic, the cap the unit-ceiling test enforces.

| crate | target | measured MB | budget MB | action | change |
|---|---|---|---|---|---|
| semio_s_artifact_sourcing_curation_history_inputs | host | 1818 | 2000 | split-families | updated (was 1549 / 1704) |
| semio_s_artifact_sourcing_curation_history_conflicts | host | 2023 | 2226 | split-families | updated (was 1713 / 1885) |
| editor_commands | host | 6003 | 6604 | split-tests | new (final ceiling 4096; not sourcing by path, listed as requested) |
| semio_s_artifact_sourcing_curation_history_close | host | 2300 | 2530 | split-tests | new |
| semio_s_artifact_sourcing_curation_history_edits | host | 1710 | 1881 | split-tests | new |
| semio_s_artifact_sourcing_curation_pane_smoke | host | 4116 | 4528 | split-tests | new (max includes a final-link observation) |
| semio_s_artifact_sourcing_curation_harness | host | 1808 | 1989 | split-tests | new |
| semio_s_artifact_sourcing_curation_harness_mount | host | 1610 | 1771 | split-tests | new |
| semio_s_artifact_sourcing_curation | host | 2628 | 2891 | split-families | new |
| semio_hub_sourcing_editor_app | host | 1732 | 1906 | split-app-fleet | new |
| semio_hub_sourcing_viewer_app | host | 1598 | 1758 | split-app-fleet | new |

Not changed: `semio_hub_sourcing_editor_app` and `semio_hub_sourcing_viewer_app` on wasm32-wasip2 (max 2267 and 2585, within their 2600 measured / 2860 budget entries).

Deliberately not added: `semio_hub_sourcing_component` (max 4439, final 4096) and `semio_s_plugin_sourcing_beams_component` (4221), `_slabs_component` (4196), `_windows_component` (4116), all wasm32-wasip2. The unit-ceiling test asserts that the sourcing closure finals have no carving entry ("carved under the final budget"), and the peers' `hub-carve-build.sh` / `hub-carve-finish.sh` own their measurement. Their over-4096 peaks remain for that owner.

## Tests
- `repo test-file` for the unit-ceiling test queued behind fleet capacity (more than 10 minutes, past the 300 s wait limit). Killed my queued runs and ran the same files directly with the repo's pinned bun (`~/Library/Caches/semio/runtimes/bun/<hash>/bun test ./<path>`), logs in `🗑️generated/`.
- Unit ceiling `🧢️unit-ceiling/🟦️.ts`: 13 pass, 0 fail (753 expect calls). Path used: `🧪️tests/🧢️unit-ceiling/🟦️.ts` (the path in the brief lacked `🧪️tests/`).
- Warden `🛡️warden/🧪️tests/🟦️.ts`: first run 69 pass, 6 fail. One failure was caused by the new entry: the stored expectation for the `semio_s_artifact_sourcing_curation|host` ceiling in `🧪️tests/🧫️fixtures/🔣️.json` said unlisted 1536; updated to listed, budget 2891, measured 2628. Re-run: 69 pass, 6 fail. The six remaining failures are not caused by the carving edit (they check real host processes, host memory at run time, and the headroom bounds):
  - MOUNTED: real children are suspended, resumed and killed by the ladder
  - MOUNTED: a fresh loop resumes what the journal of a dead predecessor records
  - identity facts: a live cargo test-binary (pid 34) appears in the fixture subjects
  - headroom law: headroomGuardMegabytes 4096 expected 3440 (warden policy, not the carving list)
  - MOUNTED: a real unit over its ceiling is not killed at this host's memory (cancelled 0, expected 1)
  - MOUNTED: a heavy tree without a grant is not ended with SIGTERM as expected (the test saw an extra pid 34)
  Not investigated further; these need an owner of the warden tests.

## Wasm
No wasm rebuild needed for the admission entries. Only the warden fixture and the policy JSON changed.

## Open items
- `carving` description in the schema says the list "may only shrink"; this change adds entries as the brief asked. Owner should decide whether the description or the list is the source of truth.
- Final-link sourcing closure (hub component and three plugin components, peaks 4116 to 4439 MB) still exceeds the 4096 MB final ceiling; the test pins them off the carving list.
- Warden test failures listed above are unresolved.
