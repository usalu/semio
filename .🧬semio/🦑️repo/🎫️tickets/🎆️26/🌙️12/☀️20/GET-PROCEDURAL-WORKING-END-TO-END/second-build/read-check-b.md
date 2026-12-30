# Read check (b): generation3d, brep extension, stdio formats, framework 3d split, step geometry split

Nothing compiled. Tree: `~/.l/3f08/release27` against `next27`. G = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Fixed

| file | fault | fix |
|---|---|---|
| `G/🧬️schema/🦀️.rs` | `closes_cycle` missing (lost hunk): `update-synapse/🔺️diff` and `🔨️modules/🏠️host` import it from the model crate (E0425/E0432) | added, text of the channel-26 staged copy `c/451bedfe9a5d` |
| `G/👁️viewer/🌐️flow-eval-chain-and-bounded-job-factory/🦀️.rs` | `preview_eval::evaluate_tick` called with 8 of 9 arguments (hand-threaded `preview_off`) (E0061) | passes `&[]`, as the viewer export does |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/.../🖊️drawing/🚪️io/🚫️refusal/🦀️.rs` | `bilingual_line` moved to framework diagnostic but not re-exported; generation2d export writer re-exports it from here (E0432) | added to the `pub use` line |

## Read, no fault found

- All 5558 manifests: parse, path dependencies and package names, workspace dependencies, features, members, no dependency cycle; the 9 new crates are members.
- `semio_*` crates named in sources are declared dependencies (only pre-existing exceptions).
- `use` and inline paths into the split crates (all dependents) and of the changed crates resolve.
- Mesh and step splits: field, method and struct-literal visibility across the new borders (heuristic), inherent and orphan impls, operations test fixtures.
- Editor instance split, stepped import, STEP export fallback (editor and viewer), paste routes, inspector outputs, 3MF codecs, brep `exportShapes`, new enum variants in the editor command list laws.

## Doubts (not changed)

Most likely first:

1. No lock names the new mesh, editor-instance and other split crates (`Cargo.lock` of root, framework and generation3d): a `--locked` build fails until the locks are refreshed.
2. Lints and privacy that only rustc sees in the mesh and step splits: unused imports, `private_interfaces` / `dead_code` on items that became `pub`, derive bounds (`RetireOwned` on `Metadata`, `Solve`, `Triangle`).
3. Editor instance split: the export works are now generic over `A: ArtifactApp<Command, Snapshot>`; inference and trait bounds are unverified.
4. `Send` bounds: `Generation3dImportWork` (holds `SteppedDocumentParse`), brep `ShapeExportJob` inside the extension resources.
5. Borrow checks in the two hand-written turn loops (`Generation3dModelImport::step`, brep `advance_export`) read sound, unproven.
6. `G/✏️editor/` still holds 0-byte files at the five old paths of the moved modules; nothing mounts them.

Not checked here: generation2d, foundation, flow outside brep, playbook, os (other reader); test run results (counts such as 45 tool proofs).
