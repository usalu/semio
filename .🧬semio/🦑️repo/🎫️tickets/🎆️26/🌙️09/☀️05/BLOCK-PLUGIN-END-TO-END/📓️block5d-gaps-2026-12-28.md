# 🖐️ Block 5D gaps, 2026-12-28

Paths are relative to `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/`.
No Rust was compiled or run. Only TypeScript tests ran.

## Decisions

| Topic | Decision |
|---|---|
| Representations selectable | Yes. They are addressable mesh rows of the part (own id, shown as world instances, listed in the 3D tree). A third granularity `representation` with targets `representation:{id}` was added and the interaction law extended on purpose. Without it a mesh can only be deleted or renamed from inspector rows. |
| Plan versus World gesture | Both hosts send `translateSelection` / `rotateSelection`. Only the World host names a selection `mode`; an empty mode means the planar poses (`angle`, `radius_2d`), a named one the spatial poses (`position`, `direction`). The two poses stay independent, as in the schema; both windows render the same document and selection. |
| One undo step | One command per release (gumball not live), one emit. |
| Gumball approach | Same as 3D: selection JSON (`transformMode`, `gumballTarget`, `gumballSelectionIds`, `gumballConfig`) in the World, the `meta` gumball layer of 2D in the Plan. The fixed `utility: select` of the plan meta layer was removed so the transform layer can take effect. |
| Fit and focus | Shift+1 / Shift+2 are host keys in both windows; the Plan also has host menu rows. The command `focusSelection` (key `f`, menu, palette) frames the selected or all grips in the World. |
| 4096 entries | Not lifted. The limit counts the rows of one part kind; the bundled examples hold three (one representation, one grip kind, one grip). |
| Inspector colours | Bound `change` without `commit("blur")`, which streams previews into `patchEntity`. Now committed once through `commit`. Read from the React host code, not tried in a browser. |
| Mesh import | Wired to the shared stored route of 3D: `openImportMesh` (mod+i, menu), `importMesh` (up to 64 MiB, inline up to 512 KiB), `importSnapshot` narrowed to JSON, text, ZIP (4 MiB). A stored mesh exports as GLB only. |
| Changed test | `bare_reference_cannot_publish_a_representation` asserted the retired `VerifiedMeshRoot` route. It is replaced by a test of the host contract: document names, empty, oversize, short and refused payloads publish nothing; a canonical byte-file URL publishes one edit and a notice. The host, not the guest, now vouches for the stored bytes. |

## Evidence

`repo tools exec --light bun -- test` on the entities and board TypeScript tests: 8 pass, 0 fail. This includes the new transform rows checked against three.js and the command surface law for the five new commands. A script check of the publication-authority rules for 5D (tool ids, contracts, job classifications against the fixture): 25 of 25.

## Open

- Compile and Rust tests (build agent).
- Nothing tried in a browser: grip drag in both windows, row menu, rename field, mesh picker, `f`.
- World context menu has no fit rows: the World fit lives inside the React component `🔍️view-fit`; a host change is needed.
- Tree search: the framework hides `Search entries` on windowed trees and shows it from 12 rows otherwise. A document larger than the visible window therefore has no search; this is framework behaviour in `🌳️Tree/🔎️search`.
- Row actions are duplicate and delete; rename is a field under the selected grip kind (label) or representation (name). Grips have no name.

## Retired mesh verification route (exchange `🧊️mesh-reference`)

Removed on the coordinator's request: `mesh_representation`, `VerifiedMeshRoot`, `MeshRootVerification` (no callers), the dependency `semio-s-artifact-stdio-gltf-model` of the exchange crate (lock update: build agent) and the unused `reference` and `large` keys of `🔣️normalized-glb.json`.

| Removed test | Where the behaviour is tested now |
|---|---|
| `stored_mesh_requires_evidence_of_the_exact_normalized_original` | The browser host owns the stored bytes: `📤️export-effects/🫙️byte-file/🧪️tests/🟦️.ts` refuses a missing blob (existing) and an altered blob (added). |
| `large_glb_uses_bounded_tree_steps_and_checks_framing` | Same file: a GLB with a wrong first chunk, a short length or a wrong version is refused as `semio-refused:malformed` before anything is stored (added). |

Ported to `picked_mesh`: `unauthenticated_stored_references_and_other_formats_are_refused` (now `only_canonical_stored_references_under_a_mesh_name_publish`), `inline_mesh_uses_the_existing_geometry_importer`, `normalized_glb_uses_its_content_with_each_original_mesh_name`.

`🔣️stored-meshes.json`: no row changed. Its `valid`, `id` and `label` columns already describe the accepting contract (five canonical stored references publish, the rest are refused); the old test ignored them.

The byte-file host test ran: 10 pass, 0 fail. The Rust side is not compiled.

## Plan gestures (same opt-in as Block 2D)

The interactive Plan meta layer now declares `localDrag: "rectangle"`, `pickDrag: "translateSelection"`, `nudge: {step: 1, large: 10}` (plan units) and no longer `leftDragPans`: press-and-drag moves an unselected grip, a drag on empty plan draws the marquee, arrows nudge, one finger still pans, mouse panning is right drag, space drag or wheel. No new route or lane. The read-only viewer is unchanged. The Rust board assertion `leftDragPans == true` was replaced by the new contract from the fixture `planGestures`.

Evidence: board and entities TypeScript tests 12 pass, 0 fail (real canvas session, marquee judged by `d3-polygon`); `🟦️block-authority-audit.ts` validated all three editors. Rust not compiled; not tried in a browser.

## First 5D test run: the six editor failures (fixed in the frozen copy and live, not rerun)

| Test | Wrong side | Why |
|---|---|---|
| `exact_geometry_media_uses_intrinsic_zip_when_mesh_exceeds_json_budget` | product | `count_value` in the exchange `🖐️5d/🧬️schema` had no `Bool` case, while the contract requires `compatibility[].bidirectional` to be a bool: every block with a rule failed with `invalid-wire-value`. Case added. |
| `puzzle_catalog_download_publishes_exact_geometry_or_a_localized_refusal` | product | Same cause; the export answered a refusal. |
| `a_byte_file_reference_publishes_only_as_a_mesh_within_the_limit` | expectation | A `0b` byte-file URL is not canonical (`parse_byte_file_url` admits 1 and more), so it is `Unreadable`. The unreachable `length == 0` branch of `picked_mesh` was removed. |
| `scene_contains_the_representation_and_grip_from_the_fixture` | expectation | A selected grip kind marks its grips, as the Plan law, the gumball and delete already do; the fixture row `gripKind:socket-kind` now says `selected: true`. |
| `renders_document_tree_board_and_world` | expectation | `2d grips` is in no render of the canvas board, also not at HEAD; it now asserts a `grip:` layer. |
| `every_authored_representation_projects_with_stable_grip_ownership` | expectation | `0.0` against `0`: rotation and scale are compared as numbers. |

Also: the history-edit law root is `../../..` (the subset, where the committed mutation cases are). No 3D code shares the `count_value` cause.

## Second 5D test run: world and catalog download (fixed, not rerun)

- **Catalog download:** no value differs. The export and the fixture differ only in the order of JSON object members in `attributes`, `authors` and representation attributes (negative zero and all bit words match). The exported file is right; the test compared order. It now compares values with `serde_json`. Independent check of the actual exported output from the failing run: 0 errors against `🖐️5d/🧬️schema/🔣️.json`, deep-equal to the fixture `wire`, which is the input of the Puzzle 5D reader tests (`🧬️geometry/🔀️projection`). Those Rust reader tests were not run by this lane.
- **World tests:** every JSON comparison against a fixture goes through one `by_value` helper. One further assertion would have failed next: viewer and editor `instances_json` differ on purpose since representations are selectable; it now removes exactly the three interaction fields, checks them, and compares the rest.
- The remaining assertions of the download test (oversized mesh, both languages) match the code path: `encoded-budget-exceeded`.

## Context menus of both windows (2026-12-29, not compiled)

- At most nine rows per level, every row with its own word in English and German, no generated group. Grips: duplicate, focus, `Kind` submenu (`More kinds` past nine), delete. Representation (the part's mesh): duplicate, add grip, delete. Grip kind: duplicate, delete. Part body in the Plan (`part`, not an entry): the add, import and export rows. Empty space with a selection acts on the selection, as in 3D.
- Every acting row carries its targets. Targets: what the surface showed selected when the menu opened, else the interaction selection; a pointed entry outside them alone. The delete row names the noun and, for several, the number.
- `patchEntity` takes `ids` to change the kind of several grips as one edit. The descriptor does not change.
- `copy` and `cut` left the menu (keys still work): `cut` would act on the selection at run time.
- Tests: `✏️editor/🧪️tests/🖱️context-menu/` (Rust, not run). The TypeScript surface law passes. One TypeScript failure in `🧩️entities/🧪️tests/🟦️.test.ts` (framing bounds): the fixture's `framingBounds` changed with the newer plan camera work, the TypeScript oracle still assumes half size 4; not touched.

## Menu follow-ups (2026-12-29, Rust not compiled)

- Copy and Cut are back (order: Kind, Duplicate, Copy, Cut, Focus, Delete). They had been removed because the framework `copy`/`cut` take no targets and act on the live selection; they are now offered only while that selection is exactly the menu's targets. A selection change after opening still redirects them (undoable). Cut is not flagged destructive, or the organizer would move it below Focus. Clipboard hooks exist for grips, grip kinds and representations; Cmd/Ctrl+C, X, V were not exercised.
- 3D delete row names its noun (`Delete vortex` / `Delete vortices (2)`, representation, entries), German with `Wirbel`. The representation is not called "part": the row removes one mesh, not the part kind.
- TypeScript framing and gesture tests derive the grip half size from the rule (0.04 of the part's longest side, as the 2D handle). 12 pass, 0 fail.

## Three 5D editor failures of 2026-12-29 (fixed in the frozen copy and live, not rerun)

| Test | Wrong side | Why and fix |
|---|---|---|
| `set_active_example_loads_forest_left_fixture` | expectation | The shipped forest example has the grips `g0` to `g10`; the test asserts exactly these ids. |
| `every_saved_document_reopens_in_a_fresh_app` | test set-up | The large-mesh step sent `ImportMesh` through the typed-command fixture helper, whose ceiling is 65,536 bytes. The shell sends a picked file as the action `importMesh`, for which the app admits `IMPORT_RAW_BYTES`; the step now dispatches that action. A typed-channel caller (not the shell) is still limited to 64 KiB, as for every app. |
| `history_edits_end_to_end` | product (framework) | `OrdinalVariant` (store receiving) and `OwnedVariantPackSource` (pack) quoted projection work but kept the trait default that refuses a paid read. Both now pay through `pay_projection_work` (new, `🗣️dsl/🧬️schema/🛫️encode`, with a test). |

Same pattern, not changed (quote work, no funded read; nothing fails on them today): `EmptyInteraction`, `IntrinsicMediaSource`, `BorrowedWireValue`, `BorrowedDiagnosticsWireValue`, durable-group `BoundSource`.

## Guest F test results: two failures (fixed in LIVE only, for guest G; not compiled)

| Test | Wrong side | Why and fix |
|---|---|---|
| `every_saved_document_reopens_in_a_fresh_app` (`unknown action key 'importMesh'`) | test | `importMesh` is an app command; the shell sends it through `handle_command`, not `handle_action`. The test now uses `dispatch_fixture_command` with the app-owned command address. |
| `history_edits_end_to_end` census, boolean unproven (2D, 5D; 3D alike) | product | The insert leaves serialise `index: null`, while the leaf schema types `index` as integer, so every history draft of such a leaf (for example toggling a rule's `bidirectional`) is refused. `index` is now omitted when absent in all insert leaves of 2D and 5D (3D: a7fa790a12e07d636). Cause read from source (found by a7fa), not run. No fixture was added. |

In guest F a user therefore cannot change a compatibility rule's direction by editing it in history.

Update: the `skip_serializing_if` change on `index` (2D, 5D) was taken back on the coordinator's word (13 leaves, live equal to F again). The history census fault is solved once in the framework by `🩹️history-appended-step-drafts.patch` (guest G), which leaves the stored form unchanged. The `importMesh` test fix is in the frozen copy and live.

On guest F `history_edits_end_to_end` stays red in 2D, 3D and 5D: known fault, fixed in guest G. The census is not loosened.

## `semio-s-artifact-block-5d-editor-tests` did not compile (test crate only)

The companion crate mounted the world window's unit tests a second time, although that file uses `use super::*` and the editor's internal crates, so it only compiles inside the editor crate (the same mount is in HEAD). The duplicate mount was removed in the frozen copy and live; all four world tests stay in `semio-s-artifact-block-5d-editor`, where they pass. No test file changed, no dependency added.
