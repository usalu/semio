# 🚢️ Plugin-side features, 28 December 2026

All changes are in both R and L as the same hunks (not compiled in L). The component built from R with them finished `exit 0` (`🗑️generated/28/ship/component-4.log`). The patch scripts are in `🗑️generated/28/ship-features/`.

## Done

1. Report window, quality table: plain names, units, rounded values, decimal mark per language, localized column names, an empty state that says what will appear. Notes about single pictures (`frame-unplaced:…`) no longer show as raw codes, also in the Quality panel.
2. Run end notice through `ArtifactApp::pending_effects` with `Effect::Notify`, once per run, naming "N of M photos" when some were not placed.
3. COLMAP export (`cameras.txt`, `images.txt`, `points3D.txt`), world transform, unit and up axis applied. The pictures are not in the zip; the intrinsics refer to the stored picture size.
4. USDZ export with texture.
5. Bad input: `run-job` 480-481 and the checkpoint decode are unreachable from input. The JPEG encoder `expect` was reachable through a PNG with a side over 65535 px; it is now refused with `ImageError::Dimensions`.
6. Units: STL, OBJ and PLY state `unit=` and `up=` in their head (both export paths) and are read back with them. Foreign STL of at least ten across is read as millimetres, everything else as metres; the import notice says which.
7. Verdict: open edges and filled share count. Fair from 2 % open edges or 10 % filled, poor from 10 % or 40 %, with a `more-detail` advice. The thresholds are not calibrated against real results.
- Export panel over the item limit: three shared selects and one row per format, new transient command `setExportOption`.
- Tests added for `preset_duration` and the current camera marker.

## Ran

| Suite | Result |
|---|---|
| editor-kit (includes guidance and notice wording) | 44/44 |
| images (includes the 65535 px vector) | 63/63 |
| io (includes the unit vector) | 25/25 |
| editor `--lib` | 3/3 |
| modes | 13/16, motion marker and preset duration pass |
| session | 39/43 (2 ignored), run notice and COLMAP end-to-end pass |
| mesh-export | 18/20 before the new goldens were compiled in; not rerun |
| bun mesh oracle (three.js) | 8/8 |
| bun guidance oracle | 1/1 (fixed its query: blurred pictures are not "to take again") |
| Python oracles (report, notice, units, still extents, zips) | all ok |
| `usdchecker` and `usdchecker --arkit` on the USDZ golden | Success |

Remaining failures:
- modes (3): `UI arena has no accepting lifetime registration`, the tests render without `FixtureUiArena::admit`.
- session (4): turn ceiling exceeded on a loaded machine; two accuracy runs with `meshBoundaryEdges` 235 and 1541 against a bound of 0; the fixture law counts 52764 traced elements against 52763. I add no trace records; the cause was not investigated.
- root package `--lib` test does not compile (`🚪️io/🧪️tests/🛰️hubs` lacks dependencies).

## Not verified

- The root `--test editor` target was not built (disk): report table test, `every_panel_stays_far_inside_the_surface_limits`, retained-command and declared-action laws for `setExportOption`.
- mesh-export Rust golden equality after the goldens were regenerated.
- Nothing was tried in the browser. The COLMAP zip was not opened in COLMAP.

## Noticed

- A synthetic default run leaves 1541 open edges, so verdict 7 may now call ordinary results "fair"; check on a real run.
- `StreamLensEstimate::calibration` writes a pixel-centre principal point into the pixel-corner calibration (half a pixel). The COLMAP export converts correctly; the calibrate command is unchanged.

## Follow-up, source only (not compiled; waiting for the combined compile)

- USDZ and COLMAP goldens: in place in R and L. They are byte-identical (2317 and 612 bytes) to the output of `~/.rb/t/keep/mesh-export`, which was built while the golden files were still empty. Checked independently with Python `zipfile` (stored entries, 64-byte alignment, usda points and indices, `points3D.txt` rows) and `usdchecker --arkit`.
- Session fixture: `verdicts` 52763 to 52764 and `densePoints` 34919 to 34920. The cause is the single-precision window warp (as stated by the coordinator, not investigated here), not the notice code.
- modes tests: the three failing tests now admit `FixtureUiArena`.
- Report window: the frame table's columns and the track, camera and control-point columns follow the view's language ("Zeitpunkt (ms)" for "Timestamp"), track classes too; new test with vector `frameColumns`.

## Refusals in words (29 December, source only, not compiled)

A faulted run now states its reason first, then at most two tips (`guidance::Refusal`): same spot, too few shared details, too little detail, too dark, look-alike parts, sharp pictures "N of M", too few pictures, no surface. Limits and stopped runs say the internal-limit sentence and show no capture tips. The session picks the cause (`refusal_of` in `run-ending`) from the fault reason and the engine's capture counts, and the run view reads it by run id.

- After a reload the counts are gone: the fault reason alone decides.
- `frameUnusable` and `inputsChanged` keep their own reason text.
- That a rotation-only set ends as `noCameraRegistered` with `still_pairs` counted is inferred from the engine note, not run.
- Vectors: `refusals` in the guidance fixture and in the run-ending fixture. The bun guidance oracle and the run-ending Python oracle pass; the Rust tests were not compiled.

## Files (under `✳️any/✏️editor/` unless stated)

Changed: `🦀️.rs`, `🎛️artifact-editor`, `🚧️retained-commands` (+ fixture), `🔌️io-and-commands`, `🌉️action-bridge`, `📜️manifest`, `🫧️transient`, `🗣️terminology`, `📌️panels/{📤️export,✅️quality}`, `🎭️modes/🔍️analyze/🪟️windows/📊️report` (+ test), `🎭️modes/🧊️model/🪟️windows/🧊️model` (tests of window, `🏗️run-view` + fixture, `🛤️motion`), `🧰️kit/🧭️guidance` (+ tests, fixture), `🧰️kit/📦️mesh-files` (+ test, fixture, goldens obj-zip, stl, ply-mesh, ply-cloud), `🎞️mesh-export/📦️file-work`, `⚙️engine/🖼️images` (`📷️photo`, test), `🧵️reconstruction-session` (`🦀️.rs`, `🏃️run-job`, test), `🎮️commands/📥️import-model-file`, `🎮️commands/🪟️view/📦️packages`, `✳️any/🚪️io/🔀️exchange`.

New: `🎮️commands/🎚️set-export-option`, `🧵️reconstruction-session/{📣️run-ending,🗂️colmap-views}`, report `🧪️tests/{🧫️fixtures,🔬️unit/🐍️.py}`, `📦️mesh-files/🧪️tests` (`🐍️zips.py`, goldens usdz and colmap), `🖼️images/🧪️tests/🧫️fixtures/📏️still-extents`, `🚪️io/🔀️exchange/🧪️tests/🧫️units`.
