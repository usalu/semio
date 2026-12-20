# WFC Plugin Gate

`repo run @semio-tech/wfc-plugin:test --language=en` launched against a captured snapshot on 2026-12-20. Capture reported 3,137 changing files and retries bounded to the latest complete file. Gate has not yet returned a verdict.

The active WFC package exists at `✏️s/🔌️plugins/🀄️wfc`; an earlier inspection accidentally selected an archived ticket copy. No WFC source files were modified.

## Example Discovery

`repo examples list wfc --language=en` returns none although the five WFC artifacts contain 13 example units under `🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples` (4, 2, 2, 3, 2). The native repository `collect_example_roots` enumerates artifact-root examples and surface-root examples, not subset-root examples. Bitmap, grid3d, and wfc3d production text snapshot modules include the subset example assets directly. Discovery is not proof of runtime registration or execution.

All five artifact root Rust modules expose examples through public reexports from their schema or test-owner crates. Static mounting does not establish UI availability. Gate passed Cargo manifest and command import preflight and remains in `graph.host.plan` after 105 seconds; no test verdict. Snapshot digest `97aa381af104`.

Focused solver check `repo test-rust --language=en -- semio_s_plugin_wfc_engine::grid_job_drive_tests::wfc_job_drives_a_grid_2d_topology_to_a_valid_commit` selected one engine library test. It is waiting for Cargo lane disk room; no verdict. Broad graph slice awaits a 2048 MB capacity grant. Blocker `g1-m20-231` records graph delay.

## Grid and WFC3D Repairs

Grid2D TypeScript now preserves tile symmetry in snapshot decoding and diff replay, includes ChangeSolver and ChangeTileSymmetry in mutation union, and validates all before/after native JSON fixtures with Ajv. Grid3D JSON snapshot schema admits solver with the same constraints as ChangeSolver; Ajv tests cover missing and invalid settings. Grid2D 28/28 and Grid3D 20/20 pass via repo tools exec bun. Grid3D Rust snapshot currently lacks solver despite fixtures and existing solver mutation leaf: these results do not prove native parity.

WFC3D native aggregate, crate mirrors, target, text and compact original binary codec include ChangeSolver. Binary tag 20 appended, operation values are validated before conversion. Rust aggregate law includes solver round trip and fixture case. Native check is capacity queued; no compile verdict.

Grid3D native core now has solver enums, restart/settings validation and job mapping, snapshot field, aggregate leaf/builder/history wiring, roster test and schema protocol/grammar. Inference, restore and editor fill share the persisted settings. `repo limits` passed both 3D artifacts (0 over; 28 manifests). Native compiler and typecheck remain capacity queued, so no compilation or runtime result is claimed. WFC3D original operation uses typed solver scalar enums and validates settings before conversion.

Grid3D mutation aggregate JSON, GraphQL, protobuf and TypeScript, text grammar, binary protocol tag 17, mutation manifest, oracle catalog and feature rows now cover ChangeSolver. The independent Python oracle replays and inverts 18 of 18 vectors after correcting its fixture root. Ajv validates all 18 aggregate mutation payloads and snapshots (21/21 Grid3D tests). Grid2D 28/28. `repo typecheck` timed out after 300 seconds without a verdict. Native checks are queued for capacity; no compiled or runtime result is claimed. Scoped `git diff --check` passes.

## Final Handover

- Grid2D: snapshot JSON/TS, diff TS, mutation TS, fixture decoder and schema suite; Python independent mutation oracle now models solver and symmetry and finds its actual fixture folder. Focused TS suite 28/28 and Python replay/diff/outcome/inverse 18/18 pass.
- Grid3D: native snapshot solver and settings mapping; mutation aggregate, leaf mount, history target and native laws; inference, resume and editor fill consume persisted settings. Snapshot JSON and mutation JSON/TS/GraphQL/protobuf, mutation manifest, binary protocol, grammar, oracle catalog, feature rows and Python oracle updated. Focused Ajv suite 21/21 and Python replay/inverse 18/18 pass.
- WFC3D: aggregate mutation and builder, two crate mirrors, target, text grammar and native text and original binary receiving, tag 20, and aggregate fixture and codec laws now include ChangeSolver. Typed solver wire enums avoid allocating temporary strings. No native compile result yet.
- Native sessions: 57572 broad plugin graph waiting capacity, 59666 WFC engine test waiting memory, 70152 WFC3D mutation test waiting memory. Existing Grid2D typecheck MCP timed out after 300 seconds without a verdict. Do not infer a pass from any live handle. Repo limits across 3D artifacts reported zero over and four near; scoped git diff --check passed.
- Follow-up: Grid2D TS `patchedTile` should omit default symmetry when applying a patch to `none`, matching canonical native serialization; the Python inverse already does so. Grid3D dependency stamp and native receiving/copy accounting need actual runtime verification.

Grid2D native tile serializer omits `none` symmetry. TypeScript diff application now removes the property for that default, and the added fixture inverse test passes. Current Grid2D suite: 29/29; independent Python replay: 18/18. This resolves the prior TS follow-up.
