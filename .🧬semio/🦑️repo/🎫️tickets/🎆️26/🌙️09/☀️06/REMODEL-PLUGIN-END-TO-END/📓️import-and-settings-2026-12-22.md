# 📓️ Photo import and settings (2026-12-22)

SUB = `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any`, E = `SUB/✏️editor`.

## 1. EXIF and focal length (was true)

- New `E/⚙️engine/🖼️images/📷️photo`: reads focal length, 35 mm equivalent, orientation, make and model from JPEG; turns the photo upright; area-resizes it to the chosen long edge and the pixel budget.
- The import command stores a pinhole camera calibration from the first photo and binds it to the stream; a photo from a differing camera raises a notice. The video frame and video byte imports use the same preparation.
- The guess max(width, height) stays as fallback and the Media panel says whether a focal length came from the camera or is guessed (EN, DE).
- Photos over about 48 KB and about 3 MB were refused by two byte limits: `E/🚧️retained-commands` (and its fixture) and `IMPORT_STAGING_MAXIMUM_CHUNKS` 128 → 512 in `🧰️framework/🔨️modules/🎠️kernel/🎞️media-jobs/🦀️.rs` (framework file, outside the assigned files).
- Fixtures: `T/🐍️photo-fixtures.mjs` (sharp/libvips as writer and oracle).

## 2. Progressive JPEG (was refused)

- The shared stdio decoder now decodes SOF2 (`🚪️io/📈️progressive`), stepped like the baseline path. No copy.
- Law: libjpeg progressive files decode pixel-equal to their baseline twins and close to libjpeg.

## 3. Settings

| Setting | State |
| --- | --- |
| Detector AKAZE | Connected: nonlinear diffusion scale space + Hessian blobs, described by rBRIEF (same descriptors as ORB, so matching is unchanged) |
| Octaves | Connected: pyramid levels of ORB and AKAZE (default 4; before, always 3) |
| Edge threshold | Connected: principal-curvature ratio rejection for ORB, Harris and AKAZE |
| Matcher, loop closure, max pairs per frame, RANSAC iterations, dense max points, DTM filter radius, GSD, ortho max px, geo origin | **Not connected yet.** Values are stated by `build_stage_settings` (`E/⚙️engine/🦀️.rs`); the consumers belong to other owners (below) |

Nothing was removed: each has an existing or wanted consumer.

`BoundedDetector` is now a struct `{policy, octaves, edge_threshold}` with constants `ORB`, `HARRIS`, `AKAZE`. One line each changed in `🏭️reconstruction/🎛️engine-vocabulary` (default constant, docstring).

### Open connections (`let settings = build_stage_settings(&params)`)

| Field | Place | Meaning |
| --- | --- | --- |
| `matcher` | descriptor matching (`🌟️feature/🧬️descriptors-matching-and-flow`, matching stage in `🔬️sparse-stages`) | `KdTree` has no implementation; an approximate search for binary descriptors has to be written |
| `loop_closure` | `🔬️sparse-stages`, the `LOOP_CLOSURE_PARTNERS_PER_FRAME` loop | skip the loop when false |
| `max_pairs_per_frame` | same pair scheduling | cap on partners per frame (sequential plus loop closure; replaces the constant 24) |
| `ransac_iterations` | `SfmConfig` in `📸️sfm/🧱️incremental-state` has no field | maximum samples of each RANSAC estimate |
| `dense_max_points` | `🧊️dense-and-meshing-stages`, where `dense_cloud` is set | thin the fused cloud to at most this many points |
| `dtm_filter_radius_m` | `👁️preview-and-products`, after `build_dtm` | `idw_fill(dtm, radius / cell, 2.0)` |
| `ortho_gsd_m`, `ortho_max_px` | same; the orthomosaic is never produced (`ortho_asset_id: None` in the session's products) | `build_orthomosaic` at this ground resolution, longest edge capped |
| `geo_origin` | geo products and export | latitude, longitude, height of the model origin |

## 4. Forms (was true)

- Cause: the command forms carried static defaults, and fields without one showed 0 or false; the parameter commands took every field, so a submit wrote the form's values over the document's.
- All 8 `set*Params` commands and `editCalibration` now take optional fields and keep what is not named. Their forms have no static defaults; switches stay unset until flipped. `setStreamSync` requires its offset instead of defaulting to 0.
- The Parameters panel now shows every setting with the document's value in an editable, labelled control (EN, DE).
- Still open: prefilling a command-palette form with document values needs a framework mechanism.

## 5. Import buttons

- Media panel and the empty Frames window offer Import Frames and Import Video as focusable, labelled rows.
- **Not done:** the Run panel. Its body is rendered by the framework tool-run extension (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run`) before the app renders; it needs an editor hook such as `tool_run_notice(snapshot, locale)`.

## 6. Pixel convention (principal point was half a pixel off)

- Stored, shown, imported and exported calibrations count from pixel corners (image centre = width / 2, as COLMAP); the engine counts from pixel centres.
- `Intrinsics::in_pixel_centres` / `in_pixel_corners` (`E/⚙️engine/📷️camera`); `stream_intrinsics` converts once on ingest. `reduced_intrinsics` and the run-job rescale were already centre-correct. EXIF and command defaults were already corner values.
- Documented on `CameraCalibration` and the `cx`/`cy` schema descriptions (EN, DE). Fixture `📷️camera/🧪️tests/🧫️fixtures/📐️pixel-corners`. Updated the expected values of the session ingest test.
- `default_intrinsics` (`🏭️reconstruction/🎛️engine-vocabulary`, not an assigned file) now converts too; no agent claimed that file.
- No intrinsics or GCP pixel observations leave or enter the engine elsewhere today.

## Sync overwrite

The stdio JPEG `🚪️io` sources were also reset to HEAD at 14:40 (not in the recovery list); redone. Copies of all files: `/private/tmp/claude-501/s/566992262527/scratchpad/keep/import-settings`. The restructured framework JPEG decoder (`🧰️framework/🔨️modules/🔲️pixels`) is separate from the stdio one and not used by remodel.

## 7. Stored photo size (was 128 KiB per file)

- `MAX_JPEG_COMPRESSED_BYTES` 131 072 → 1 048 576.
- A photo no longer enters history as one string: a close step releases at most 1 048 576 bytes, so an app holding a 1.39 MB `create-asset` payload could not be closed. All imports (`stored_asset_mutations`) now write `append-content` ops of 16 leaves (64 KiB) and bind the asset with `rebind_asset`; the inverses of `remove-content` and `delete-asset` rebuild content in ops of the same size.
- Open: `rebind_asset` is a `commit-reconstruction` that restates the result lanes of the base, so a concurrent remote result commit could be overwritten. A dedicated `bind-asset` mutation would remove that.
- A reduced photo raises the notice `import_reduced` (EN, DE; name, old and new size) once per import.
- The pixel budget is now `images::MAX_STILL_PIXELS` = 7 680 000 (changed by another agent).
- Command wire: the app's action bridge refused a command over 65 536 bytes. `E/🎛️artifact-editor` now declares its own command producer: `importFramePayload`, `importVideoFramePayload` and `importVideoBytesPayload` may use the retained raw bytes. No framework change.
- The typed fixture dispatch (`dispatch_original_fixture_command`) always uses the runtime bound, so large imports must be tested through the action dispatch.

## Limits

- The chosen long edge (default 1600 px) and `MAX_STILL_PIXELS` decide the stored size.
- The first photo's camera applies to the whole stream. Video files carry no EXIF.
- Decoding a large photo runs synchronously inside the import command, without progress.

## Large photo: the reload stall is fixed

Cause: `load_document` in the framework laws never arms a host lifetime, so `next_archive_host_event` returned early and no turn got a successor stock. While the return source holds claims, `renew_turn` takes the pinned path, which does not restore it. The whole load therefore drew on one lifetime item stock. The two history digests are charged one item per byte (about 6.7 million items for a 2.5 MB history) and emptied it, after which every step saw `maximum_items: 0`.

Change (`🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading`): each archive command is issued its successor stock, armed or not; an armed meter restarts as before. This is a law-harness fix. It follows the harness's own statement that the host funds each native event afresh; that the shipped host does so for maintenance turns is not verified.

Evidence, same saved document (623 pack bytes, 2 480 463 history bytes): failed before (`no record progress for 45000 turns`, 629 s), passes after (468 s). Trace: the replay commit of edit 0 advanced normally through metadata stages 0 to 6; edit 1 entered with 6 734 863 items and was not entered again after the digest step. Not the cause: `advance_commit_metadata` and `built()`.

The stall rule: "can never fit" already exists (`refuse_below_ceiling` in `built()` errors with currency, floor and ceiling). "A repeatedly starved step gets its own turn" was not added: nothing was competing for the stock, it was spent for good.

Reproduction: `a_saved_large_photo_document_loads` (ignored; `SEMIO_RELOAD_DIR`, `SEMIO_RELOAD_SIZE`). No size threshold was searched.

Still open: the third case of `a_detailed_photo…` (2900x2176 noise, a 14.7 MB camera file) now is reached and fails at import: `command wire exceeds its declared maximum: 19649849 bytes over 16842752`. The 1600x1200 and 3200x2400 cases pass import, save, reload and decode. This belongs to the deferred input bounds for 12 and 48 MP photos. The law was not weakened.

## Raising the cap to camera size (3 to 8 MB unchanged)

Not done; the cap stays at 1 MiB. Raising it alone breaks photos silently further on:

| Limit | Place |
| --- | --- |
| reload stall (above) | store initializer |
| still input of a run: 1 114 112 bytes | `E/🧵️reconstruction-session/🧭️run-contract` `MAX_STILL_INPUT_BYTES` (run-job owner) |
| one staged import: `IMPORT_STAGING_MAXIMUM_CHUNKS` 512 × chunk size; the command and retained raw bounds follow it | kernel `🎞️media-jobs`, `E/🚧️retained-commands`, `E/🎛️artifact-editor` |
| the chosen long edge (default 1600) re-encodes any larger photo | import settings: "unchanged" needs a "keep original" choice |

Document-wide limits (for example 30 photos of 5 MB) are **not measured**; the reload stall already appears at about 1 MiB a photo.

## Tests

From the repo root, `export SEMIO_UNIT_CACHE_REMOTE=off`, `T` = this ticket.

| Command | Result |
| --- | --- |
| `sh T/🐍️cargo-stdio-jpg-test.sh` | stdio-jpg-inferences 11/11 |
| `sh T/🐍️cargo-multi-test.sh "<packages>"` (`--lib`) | modes 7/7, images 43/43, camera 16/16, feature 35/35, editor lib 6/6, editor-kit 9/9 |
| same, engine | 17 pass, 2 fail (`video_in_yields_watertight_mesh_out`: 0 triangles; `sparse_speed`), 5 ignored; reconstruction files, others editing |
| same, `semio-s-artifact-remodel-remodeling` | 43 pass, 1 fail (`sqlite_snapshot_remodeling_all_cells…`, watertight report 24 vs 21) |
| `sh T/🐍️cargo-editor-test.sh import a_video photos_in a_detailed mints` | 28 pass, 1 fail (`a_detailed_photo`, reload) |
| coordinator's last run (`finalize.log`) | 24 ok, 3 fail (`a_detailed_photo`, two `synthetic_orbit`), no summary line |
| `sh T/🐍️cargo-target-test.sh … assets` | 1 pass, 18 fail: "committed vector … must exist"; the harness looks under `🪆️subsets/🧪️tests` instead of `✳️any/🧪️tests` |

The harness path is now five levels up (`🧫️committed-vector`); not rerun. Until then the chunked inverses of `remove-content` and `delete-asset` are **not verified by the vectors**. Nothing was checked in the real browser app, and no wasm component was built.

`T/🐍️cargo-stdio-mp4-test.sh` already sources the frozen copy before `cargo update`; nothing to fix.

Latest runs: `sh "T/🐍️cargo-editor-test.sh" a_saved_large --include-ignored --nocapture` 1/1; `sh "T/🐍️cargo-editor-test.sh" import a_video photos_in a_detailed mints` 28 pass, 1 fail (the third case above). Not rerun after the harness change: other laws using `load_document`, replay unit tests.

## Large camera files (2026-12-23)

- **Refusal per photo (TypeScript, ready for the cut).** `stagedImportSelectionV1` drops the files one staged import cannot carry (about 12 MiB today), the rest imports, then one notice names them (`import-files-too-large`, en/de). One notice for all, because the shell shows one transient notice at a time. Tests: media-import 12/12 with `T/🧪️vitest-photo-import.config.mjs`, which stubs one module another change had not written yet (`📡️replication` blob wire). The host-effect test did not load (`🖼️media-clipboard/🧭️route/🟦️.ts` missing), so the notice wiring is syntax-checked only.
- **40 MiB cap (live only, not offered).** `🎠️kernel/🎞️media-jobs` `IMPORT_STAGING_MAXIMUM_CHUNKS` is 1792. To offer after the acceptance cut, together with `MEDIA_IMPORT_STAGED_MAXIMUM_BYTES` in `🎞️media-import` (still `512 *`, must become `1792 *` in the same install). Then `a_detailed_photo…` case 3 and the refusal limit need a run; a refusal above 40 MiB follows from the constant.
- **Large PNG stills.** A still above the stored bound is now stored as a JPEG whatever its format, so a PNG above 1.06 MB no longer reaches the reconstruction decoder.
- **Settings nothing computes.** Matcher, geo origin, ground sample distance, DTM filter radius and orthophoto size are no longer offered; schema and commands still carry them.
- **Not started: working quality and "keep original".** Pictures move to blobs (`📓️large-content-blobs-2026-12-23.md`) and the import commands are being changed for it, so raising `MAX_JPEG_COMPRESSED_BYTES` while bytes live in the document would only grow histories.

## 40 MiB photos, prepared for the recut

Patch: `T/🩹️photo-import-40mib.patch` (already applied in live). Staging cap 512 → 1792 chunks (56 MiB of data URL, files up to about 42 MiB) in `🎠️kernel/🎞️media-jobs` and `MEDIA_IMPORT_STAGED_MAXIMUM_BYTES`; both also set in `~/.rb/rm` (not `~/.rb/pg`). Rust and TypeScript must enter the same cut: a new shell on an old component aborts the whole selection for a 12 to 42 MiB photo. Notice texts need no change (the limit is computed). `a8f1ed801754ebb1d` edits none of these constants.

Limits along the path: staging cap (raised); remodel retained route = cap + 64 KiB (follows, 58 785 792 bytes, above the 19 649 849 the law needs: arithmetic, not run); host command pages and `COMMAND_MAXIMUM_BYTES` 8 MiB apply per 32 KiB chunk (fine); **guest memory and the JPEG decoder (not fixed, below)**. The video fallback in `🎞️media-import` shares the constant, so videos up to about 42 MiB now reach the command.

### Peak guest memory per photo (estimate from the code, not measured; plugin and document heap not included)

The decoder keeps one `f64` per sample (`🪜️step-decoder`) and allocates RGBA while the planes live; progressive files add `i16` coefficients. 4:2:0 assumed (4:4:4 doubles the planes).

| Photo | planes | RGBA | transfer copies | peak baseline | peak progressive |
|---|---|---|---|---|---|
| 12 MP, 5 MB file | 146 MB | 49 MB | about 25 MB | about 220 MB | about 260 MB |
| 48 MP, 15 MB file | 585 MB | 195 MB | about 75 MB | about 855 MB | about 1.0 GB |

The guest memory links at most 512 MiB (537 MB), the default shard budget in code is 256 MiB with refusal at 85 % (228 MB); what the browser grants remodel was not checked. So **48 MP cannot be imported** and 12 MP is at the limit. A failed plane reservation is reported as a generic import notice; an RGBA allocation that fails would trap. Needed next: integer planes in the stdio JPEG decoder (about 1.5 bytes per pixel instead of 12) and half-scale decoding for photos above 4032 px.

TypeScript tests: media-import and host effect 18 pass, 1 fail. The failure (`a dropped file … without opening a picker`) is in another change's half-done preselected-file path (`document-load-effects` line 217 still opens the picker). No cargo run.

## 12, 24 and 48 MP photos in a small guest (2026-12-23)

**Correction of the estimate above:** the browser does not hold remodel to 256 or 512 MiB. The hub composition declares `memory_bytes` 2 GiB and `minimum_memory_bytes` 512 MiB (`🌎️hub/🧩️compositions/📸️remodel`); `ActivationRegistry.memoryGrantFor` grants 2 GiB on desktop, 1 GiB on a tablet, 512 MiB on a phone, the shard worker writes it into the core memory maximum, and the guest's 85 % refusal uses it (`📓️guest-memory-and-crash-surface-2026-12-23.md`, which also covers the video run). Plugins registered from a build-time catalog carry no declaration and native hosts grant nothing: both stay at the linked 512 MiB. The 256 MiB shard budget is not the memory grant.

**Decoder** (`T/🩹️jpeg-bounded-scaled-decode.patch`, applied in live; the ticket's Cargo scripts copy jpg and remodel into `~/.rb/rm`):
- `u8` sample planes; the RGBA path holds one MCU row and writes it out before the next.
- Progressive keeps only `i16` coefficients; a reduced decode keeps only those that reach the output plus one nonzero bit per dropped one (40 bytes per block at 1/2 instead of 128).
- DCT-domain 1/2, 1/4, 1/8, each chroma axis transformed larger where that spares upsampling (`with_reduction`, `decode_jpg_reduced`, `jpg_reduction`, `jpg_frame_size`); `prepare_photo` picks the strongest reduction that still covers the kept size, and the focal length is computed for the stored raster from the file's own size.
- Remodel `encode_jpeg` no longer copies the raster before encoding.
- Full-scale output can differ from the previous decoder by rounding (samples are rounded before the colour conversion, as libjpeg does). Oracle: the `image` crate, mean error < 2 at full scale, < 3 reduced.

Bounds of the peak law (decoder allocations on top of the compressed file, `🧫️fixtures/🔬️scaled`): 12 MP 55 / 90 MB (baseline / progressive), 24 MP 105 / 180 MB, 48 MP 55 / 135 MB. 24 MP is the worst case: 5712 px cannot be halved and still cover 3200 px. The bounds do not include the file, its data URL while staged, or the resize and re-encode that follow (about 80 MB at most, after the decode is freed).

Measured (package `semio-s-artifact-stdio-jpg-inferences`, `T/🐍️cargo-stdio-jpg-bounded-test.sh`, which drops the jpg SQLite snapshot tests in the frozen copy only: they do not compile against the current value-retirement API): **15 passed, 0 failed**, including the tolerance law against the `image` crate at full and reduced scale and the peak law. The remodel side (`prepare_photo` with a reduced decode) is not yet compiled or run.

| Photo | Baseline peak | Progressive peak |
|---|---|---|
| 12 MP | 49 MB | 85 MB |
| 24 MP | 98 MB | 172 MB |
| 48 MP (decoded at 1/2) | 49 MB | 128 MB |

## EXIF review follow-up (2026-12-23, after 20:05; uncompiled, not in tonight's recut)

From `📓️exif-review-2026-12-23.md`, done in this order:

- **32-bit overflow:** every directory offset is added with checked arithmetic; a hostile block gives "no metadata".
- **One camera per lens:** photos of the same raster whose focal length differs by at most 2 % share a stream and its camera; others get a stream of their own (the engine already calibrates and refines lenses per stream, so there is no schema change). Portrait and landscape of one lens are two cameras, because intrinsics are stored in pixels. Frame times count over the whole import, so capture order survives. The Media panel therefore names the focal source per camera. Fixture `📷️photos/🔣️cameras.json`.
- **`photos:in`:** goes through `prepare_photo` (upright, reduced, EXIF focal) with the same grouping.
- **Digital zoom:** applied to the sensor-derived focal length only, on the assumption that the 35 mm equivalent already includes it. PNG `eXIf` is read too. Plausible focal ratio 0.3 to 12. Fixture and TypeScript check (sharp/libexif, mathjs) taken from the review: 3 of 3 pass.
- **Not taken:** assumed ratio 0.8 (lands with the quality work), their focal source asset and texts.
- **Video container metadata:** not read (MP4/MOV carry make, model and sometimes a focal length in `udta`/`meta` atoms).

To run: `T/🐍️cargo-multi-test.sh semio-s-artifact-remodel-remodeling-images`, `T/🐍️cargo-editor-test.sh panels photo import photos_in`.

## Mixed cameras and one model (2026-12-23)

Pair selection, registration, dense stereo and meshing run over all accepted frames; no stage separates streams, so a mixed set becomes one model. Added: streams whose calibrated rasters are each other turned by 90° at the same focal length share one refined lens (`lens_streams`, `🔬️sparse-stages`), each stream still getting its own lens estimate. Test `🔬️unit/🎥️mixed-cameras` with `🧫️fixtures/🎥️mixed-cameras.json`: not yet compiled or run.
