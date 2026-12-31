# 🔎️ Name hints judged by reading (31 December, about 05:15)

Nothing was compiled. `…` stands for the artifact's `🏅️standards/🔖️1/🪆️subsets/✳️any`. Times are December, from the journals. "Unsent" says where the defining text may be. No saved unsent list exists for g1-m10, g1-m16 or g1-m21, so none of those guesses is confirmed.

## Real breaks in non-test code

| Place | Owning crate (workspace) | Proof | Last to live | Proposed mend | Unsent elsewhere? |
|---|---|---|---|---|---|
| Sequence `…/🚪️io/🔀️exchange/🦀️.rs:347,377`, `semio_s_artifact_stdio_csv::text` | `semio-s-artifact-sequence-sequence-tests` (sequence artifact). A library crate despite its name: `🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs:35` mounts `🚪️io` | csv root `📊️csv/🦀️.rs:68` has `text` only inside `standards::…::io`; no root re-export or glob | g1-server 30 20:03 (before that g1-m21 23 23:38). Same lines already in git 24 December. csv root unchanged in the 800 h read | Use `semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::{encode_csv_with, decode_csv_with}`, as other plugins do | Unlikely to be needed |
| Sequence `…/🚪️io/🦀️.rs:67,72` and `🏅️standards/🔖️1/🦀️.rs:37-38`, `SEQUENCE_IMPORT_STDIO_KINDS`, `SEQUENCE_EXPORT_STDIO_KINDS` | the `-tests` and `-v1` crates; defining crate `semio-s-artifact-sequence-sequence-schema` (sequence artifact) | Defined at `…/🧬️schema/🦀️.rs:9,11`; the schema package root `🧬️schema/📦️packages/🦀️rust/🦀️.rs` re-exports other items but neither constant | io and schema leaf: g1-m21 24 00:28 (set of 12). Package root: not in the journals read, file dated 5 December | Add to the package root: `pub use crate::standards::v1::subsets::any::schema::{SEQUENCE_EXPORT_STDIO_KINDS, SEQUENCE_IMPORT_STDIO_KINDS};` | Possibly g1-m21 (package root) |
| Draw `…/🚪️io/📤️export/…/📖️pdf/…/🧵️write/🦀️.rs:10` (also `📜️eps/…/🧵️write/🦀️.rs:11`), `crate::scope_geometry` | `semio-s-artifact-draw-drawing-write` (drawing artifact), lib `📤️export/🦀️.rs` | No `mod scope_geometry` anywhere in draw. The file `🧵️serializers/🎟️work/📐️scope-geometry/🦀️.rs` is there, mounted by nobody, and has all the imported names | pdf write g1-m10 31 04:24; scope-geometry g1-m10 27 06:24, g1-server 30 19:43; export root g1-m21 24 01:17 | In `📤️export/🦀️.rs`: `#[path = "🧵️serializers/🎟️work/📐️scope-geometry/🦀️.rs"] pub(crate) mod scope_geometry;`. Note: the export root also mounts no `eps` serializer | Probably g1-m10 (export root with the mount, likely also `eps`) |
| Puzzle 5d `…/✏️editor/✍️artifact-editor/📥️catalog-file/🦀️.rs:6`, `schema::kind_catalogs` | `semio-s-artifact-puzzle-5d-puzzle5d` (puzzle 5d artifact); mounted via `✏️editor/🦀️.rs:186` | The editor mirror `✏️editor/📦️packages/🦀️rust/🪞️mirror/🦀️.rs:12-18` exports `play_snapshot`, `document_records`, `snapshot`, `mutations` only. `mutations::replace_kind_catalogs` on the same line resolves | catalog-file g1-m16 29 12:24; mirror g1-m16 29 21:08 | In the mirror's `schema`: `pub use semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs;` (dependency already in Cargo.toml) | Possibly g1-m16 |
| Same file, line 9, `semio_s_plugin_puzzle_assembly` | same | Not in `✏️editor/📦️packages/🦀️rust/Cargo.toml`; declared at workspace `🖐️5d/Cargo.toml:256` | Cargo.toml g1-m16 29 21:04 (again g1-server 30) | Add `semio-s-plugin-puzzle-assembly = { workspace = true }` | Possibly g1-m16 |
| Spatial kernel `…/📤️mesh-export/🧊️v2-reach/🦀️.rs:74,209,227` and `🧊️v2-vertices/🦀️.rs:183-258`, `representation::curve` / `::surface` | `semio-s-spatial-kernel-semio-mesh-export` (`✏️s`) | `🧊️3d/📐️brep/📸️representation/🦀️.rs` re-exports only `arena` and `contract` (plus modules `error`, `topology`) | v2-reach g1-m16 30 17:18; v2-vertices g1-m21 30 12:46; representation root unchanged since 20 09:53 | Import from `semio_framework_3d_brep_curve::{Curve2, Curve3}` and `semio_framework_3d_brep_surface::Surface` (also in `tests.rs`); add `semio-framework-3d-brep-surface` to the mesh-export Cargo.toml (curve is there) | Possible (g1-m21 or g1-m16, as a re-export in representation) |
| Renderer Shell `…/🌉️agent-artifact-route/🦀️.rs:6`, `agent_mode_target` | defining crate `semio-renderer-wgpu-agent-elements` (root workspace) | `pub fn` at `AgentBridge/🎯️targets/🧊️wgpu/🧠️bridge-state-and-dialer/🦀️.rs:209`, in a private module; the `pub use` list at `🧊️wgpu/🦀️.rs:48-53` omits it | route g1-m21 23 07:36; definition g1-m21 23 07:10; `🧊️wgpu/🦀️.rs` g1-m14 23 04:46 | Add `agent_mode_target` to that `pub use` list | Probably g1-m21 |

## False alarms

| Hint | Resolves through |
|---|---|
| Flow form `ui::field(label)` | builder `field`, `🖱️ui/🧬️contract/🏗️builder/📚️stack-container-text-and-button-builders/🦀️.rs:117`, via `🏗️builder/🦀️.rs:41-42` and `pub use semio_ui_contract_builder::*` (`🧬️contract/🦀️.rs:7`). The seven-argument `field` is in the private `typed_copy` module |
| Trinity rewriting `semio_ui_contract::field` | the same builder function |
| Hub acoustic `semio_framework_pack` (room-exchange, and the test in room-artifact) | dependency at `🔊️acoustic/🧩️component/📦️packages/🦀️rust/Cargo.toml:35` (g1-server 30 19:46) |

## Test code (short list, not studied deeply)

- Draw mounted scene integration test, line 69: `canvas::render` gets 11 arguments, the function at `…/🖼️canvas/🦀️.rs:644` takes 12. Looks real.
- Process3d interaction-behavior test: `axis_angle_from_up_to` is defined nowhere in process3d. Looks real.
- Puzzle 5d `🔖️byte-roots/🧪️tests/🔗️integration.rs`: `schema::kind_catalogs`, mended by the mirror line above.
- Spatial `🧊️v2-vertices/tests.rs`: same break and mend as above.
- Sequence hub tests: the stdio semio model crates (excluded, handled elsewhere).
- Energy `media_export`, raster `editor`, puzzle 3d `editor`: not judged.
