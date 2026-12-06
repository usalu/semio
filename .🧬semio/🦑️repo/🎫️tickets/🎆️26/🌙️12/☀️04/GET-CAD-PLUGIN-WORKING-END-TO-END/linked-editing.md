# Primitive Hashing and Linked Editing

Implements `✏️s/🔌️plugins/📐️cad/AGENTS.md` (`## Primitive`, `## ModelSpace`).

## Design

- **Hash = derived read side.** A primitive hash is recomputed from the geometry on demand, never stored. Mutations stay events (`translatePrimitive`), hashes follow.
- **Merkle content hash.** vertex = position; edge = curve scalars + ordered vertex hashes; wire = ordered edge hashes; face = surface scalars + ordered wire hashes; shell/solid = sorted child hashes. Ids and attributes are never inputs, so equal primitives hash equally across models (a shape box face and the energy wall that references it).
- **Digest.** 128-bit FNV-1a over `kind|payload`, 32 hex digits. Scalars are quantized to integer nanounits (`floor(v*1e9+0.5)`), so there is no float formatting in the payload and Rust, TypeScript and Python agree bit for bit.
- **Linked edit.** `apply_linked_edit(models, origin, TranslatePrimitive{id, delta})`: look up the primitive's kind+hash in the origin; in every model translate the vertices of every primitive with that kind+hash; refit planar faces that touched moved vertices (centroid origin, Newell normal, sign kept); recompute hashes.
- **Unlink warning.** A model that shared at least one hash with the origin gets a `cad.link.models-unlinked` warning when (a) it has no equal-hash counterpart of the edited primitive, or (b) a primitive of it changed that has no counterpart in the origin (a foreign primitive reached by the edit), or (c) equal-hash primitives diverged. Models sharing nothing are never warned.
- **Transfer.** `transfer_primitives(source, faceIds, prefix)` copies faces with their subtree under prefixed ids (scalars untouched, hashes identical): the primitive side of `spatial.shape -> aec.building.energy` (walls, roof, base plate reference the box faces).
- **i18n.** Notice `cad.link.models-unlinked` in en + de, Rust table `✏️editor/📣️fault-notices` and TS `modelsUnlinkedNotice` (`{en,de}` label).

## Files

Rust (authoritative):
- `…/✳️any/🧬️schema/💡️inferences/#️⃣primitive-hash/🦀️.rs` (+ `🧪️tests/🔬️unit/🦀️.rs`)
- `…/✳️any/🧬️schema/💡️inferences/🔗️linked-edit/🦀️.rs` (+ `🧪️tests/🔬️unit/🦀️.rs`)
- `…/✳️any/🧬️schema/💡️inferences/🦀️.rs` (mounts both modules)
- `…/✳️any/✏️editor/📣️fault-notices/🦀️.rs` (en/de notice)

TypeScript mirror:
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/📐️geometry/🟦️.ts` (Merkle hash functions, `fnv1a128Hex`, `primitiveTicks`; replaces the id-based 32-bit hashes)
- `…/📐️geometry/🧊️model/🟦️.ts` (`hashModelPrimitives` bottom-up)
- `…/📐️geometry/🔗️linked-edit/🟦️.ts` (new) with barrel `📦️packages/🟦️typescript/📐️geometry/🔗️linked-edit/🟦️.ts` and `package.json` export
- barrel re-exports renamed in `📦️packages/🟦️typescript/📐️geometry/🟦️.ts` and the cad `🫀️kernel` barrels
- existing hash test adapted: `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/📐️geometry/🧪️tests/🧪️semio-tech-cad-js-core-vec/🔁️model-space-and-transformations/🟦️.ts`

Language-agnostic test data (schema first): `…/✳️any/🧪️tests/🧫️fixtures/🔗️linked-editing/📋️schema.json` and `🔣️.json` (box, transfer to energy, four cases, hash vectors), TS test `…/✳️any/🧪️tests/🔗️linked-editing/🟦️.test.ts`.

## Cases (fixture)

1. Move the vertical edge `ev1` in the shape: south and east walls, roof and base plate move in the energy model, north and west stay, no warning, all transferred faces keep equal hashes.
2. Same from the energy model: the shape follows.
3. Edit an energy-only window edge: shape cannot follow, warning for `shape`.
4. Energy has a foreign face sharing a moved vertex: warning for `energy` listing the changed foreign primitives.

## Verification

- Third-party/independent validation: published FNV-1a 128-bit vectors (`""`, `a`, `foobar`) asserted in Rust and TS; fixture `hashVectors` were produced by an independent Python implementation (`scratchpad/vec.py` logic) and are asserted in Rust and TS.

## Schema and facets

`primitiveHashes` (rows `{kind, id, hash}`) is a field of `CadInference`; the JSON schema, TS, GraphQL, proto and Rust-leaf facets in `...inferences/` carry it by hand to match the struct. The linked-edit shapes (`CadGeometryEdit`, `CadLinkedPrimitive`, `CadUnlinkWarning`, `CadLinkedEditResult`) live in `...inferences/linked-edit/schema.json`. The edit is a batch `translatePrimitives` with a list of moves.

## Real flow

### TypeScript
- `applyTransformation` shares geometry maps with the source, so source and target hash identically. `commitDiffLinked` (`spatial-kernel/geometry/linked-edit`) snapshots every model of the `ModelSpace`, applies a vertex-move diff to the origin, carries it into every linked model (models sharing the origin's vertex records are thereby already edited) and returns the history inverse and the unlink warnings.
- `InteractionRuntime.runCommit` uses it when `InteractionRuntimeOptions.linkedSpace` is set and returns each warning as a `cad.link.models-unlinked` message.
- Dev test "a real move commit in the shape model follows the from_geometry energy model" runs the real `applyTransformation`, then a real move diff through `commitDiffLinked`, and asserts both models moved, equal hashes and no warning. It exposed two bugs now fixed: snapshots must copy records (`applyModelDiff` edits in place) and the "before" hashes of models sharing records with the origin must be taken before the origin edit.

### Rust (native, written against real signatures, not compiled by this agent)
- `apply_transformation_entries(snapshot, children, qid)` (kit) is no longer a stub: the bundled asset is interpreted by `transformation_apply::apply_transformation` (inferences, `🔁️apply-transformation`), data-driven over the JSON spec: all 10 assets are parsed (`CAD_TRANSFORMATION_ASSETS`); `from_geometry` runs the derive (collect solids, drop faces consumed by contact pairs, classify by rules incl. z bands, merge by plane, opening rule from face fields, `ensure`), every other asset keeps the source objects whose typology it lists. The geometry is returned untouched, so every primitive keeps its hash and the panes link. The `ApplyTransformation` command now emits Remove(target objects) + Create(derived objects) entries on the target pane and still refuses by name when the qid has no asset or no pane pair (e.g. `...fem.solid` has no pane).
- Shared fixture `...✳️any/🧪️tests/🧫️fixtures/🔁️apply-transformation/🔣️.json` (object counts per typology for a single box and two stacked boxes, kept typologies of a non-derive asset) is asserted by Rust (`🧪️tests/🔬️apply-transformation-unit`) and by the TS dev test "from_geometry matches the language-agnostic fixture shared with the Rust interpreter".

### Notice channel, persisted primitive moves, derived topology (this iteration)

- Notice channel: a commit that succeeds can carry typed notices. `Emit.events` is the channel (no framework change, no fault, so the commit stays valid): the app event `cad.notice` with payload `{code, severity:"warning", params:{origin, model}}`. Schema `inferences/📣️notice/🔣️.json`; Rust `notice::{CadNotice, cad_unlink_notice, CAD_NOTICE_EVENT_KIND}`; TS twin `cadNoticeOf(warning)` in `linked-edit`. The UI resolves `code` to its en+de text (`cad.link.models-unlinked` in the editor fault notices) and fills the params; kit `cad_unlink_notice_events` emits one event per distinct (origin, model) pair, panes named by their model definition id.
- Persisted moves: the transform interactions' `CommitOutcome::Move` splits its targets into object ids (relative `Transform` drag as before) and sub-object ids (vertex/edge/face/...), which become `CadToolEntry::MovePrimitives`. `cad_resolve_primitive_moves` (kit) reads every topology child, runs `brep_bridge::linked_brep_move` (same-hash linking by content hash across children, unlink warnings), and replaces the entry by one `CadToolEntry::BrepLeaves` per changed child. `cad_tool_entries_emit` (transform) turns those into `ChildEmitPreparation::of_owned::<SemioBrepSnapshot, SemioBrepMutation>("breps", child_id, leaves)` inside the same emit, hence the same transaction. The leaves are `MoveVertex` for every moved vertex, `ReplaceCurve` for changed line edges and `ReplaceSurface` for refitted planar faces (diff of before/after by `brep_leaves_of_edit`). `engagement_emit` (commands) wires resolution and attaches the notice events. A move naming a primitive no child holds is refused as `cad.link.edit-refused`.
- Derived topology: `apply_transformation_entries` gives every derived object of the target pane the `solid_handle` of the source pane's topology child (when the source is backed by a brep child), so `CadComposedPane::compose` binds that child for the target pane and the derived objects render from the shared topology; a later move then reaches both panes through one child (shared children link by identity).
- Shared fixture: every case of `🧫️fixtures/🔗️linked-editing/🔣️.json` now also carries `expect.leaves` (per model: `moveVertex`, `replaceCurve`, `replaceSurface`, ids sorted) and `expect.notices`; schema extended; asserted by the bun test (TS) and by the Rust `brep-bridge-unit` tests (leaves and notices through the brep bridge).
- Tests added: TS bun test asserts leaves and notices for all 12 cases; dev vitest gained "every derived object of a from_geometry transfer resolves its primitives in the target topology"; Rust `brep-bridge-unit`, `notice` (payload), kit `notice-unit` (event dedupe and relabel, pass-through), transform and apply-transformation unit tests.

### Rust files changed this session (all uncompiled by this agent)

Base `...✳️any` = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any`.

- `🧬️schema/💡️inferences/🦀️.rs` (mounts), `📦️packages/🦀️rust/Cargo.toml` (dep `semio-s-artifact-stdio-semio-base`)
- `🧬️schema/💡️inferences/🔗️linked-edit/🦀️.rs` (`wire_vertex_chain` pub(crate)), `🔁️apply-transformation/🦀️.rs` (new), `🧱️brep-bridge/🦀️.rs` (new), `📣️notice/🦀️.rs` and `📣️notice/🔣️.json` (new)
- `🧬️schema/💡️inferences/🧪️tests/🔬️apply-transformation-unit/🦀️.rs`, `🧪️tests/🔬️brep-bridge-unit/🦀️.rs` (new)
- `✏️editor/🎭️modes/✏️edit/🛠️tools/🧭️transform/🦀️.rs` (`MovePrimitives`, `BrepLeaves`, emit wrapper)
- `✏️editor/🧰️kit/🦀️.rs` (`apply_transformation_entries`, `cad_resolve_primitive_moves`, `cad_unlink_notice_events`, Move split; obsolete `CadLinkedMove` removed), `✏️editor/🧰️kit/📦️packages/🦀️rust/Cargo.toml` (dep `semio-s-artifact-stdio-semio-brep`), `✏️editor/🧰️kit/🧪️tests/🔬️notice-unit/🦀️.rs` (new)
- `✏️editor/🎮️commands/🔄️transform/🦀️.rs` (ApplyTransformation handler), `✏️editor/🎮️commands/🤝️engagement/🦀️.rs` (`engagement_emit`)
- `✏️editor/📣️fault-notices/🦀️.rs`, `✏️editor/🦀️.rs` (en+de unlink notices, re-exports)

### Bundled scenes become topology children, curved kinds follow (follow-up iteration)

- Which panes were scene-backed: the only bundled example is Concrete Forest Left (`CAD_EXAMPLE_FOREST_LEFT`); its four panes read the immutable catalogue scene (`cad_bundled_pane_scene`), the four empty panes of a new document read an empty scene. Every primitive of the forest lived only in that scene's raw `CadGeometry`, so a primitive move had no topology child to land on and was refused.
- Root fix, event-sourced: `forest_play_document` now declares one topology child per pane (`cad_named_pane_topology_child`, id `<model child stem>-topology`, `s.stdio.semio@v1/brep`). The child is born from the scene: `cad_genesis_child_pack(snapshot, "breps", id)` hands out the pack of `brep_of_geometry(scene geometry)` (the catalogue `cad_bundled_pane_topology`), the initial create content of the child, with the geometry's own ids so hashes and linking survive. From then on moves are `MoveVertex`/`ReplaceCurve`/`ReplaceSurface` leaves on that child (the same path as any other topology child, linked across panes by hash).
- Reading back: `CadComposedPane::compose` overlays the child's content onto the pane geometry (`overlay_brep_on_geometry`: vertex positions, plane origins and normals, circle/ellipse centers, nurbs poles) only when the child differs from its born content, so an unedited pane keeps the shared genesis `Arc` and its tessellation cache. Anchors and sampled polylines stay with the scene.
- Derived topology fallback: when the source pane's objects carry no `solid_handle`, `apply_transformation_entries` binds derived objects to the source pane's topology child.
- Curved kinds: `brep_leaves_of_edit` is now `Result`. Lines and planes as before. Circle, ellipse and nurbs curves and cylinder, cone, sphere, torus and nurbs surfaces follow a rigid translation of all vertices they are bounded by (center, origin or control points shift: `ReplaceCurve`/`ReplaceSurface` carry the translated primitive). A move that would deform them (one end of an arc, one corner of a cylinder face) cannot be represented by that kind: a circle through moved endpoints is not a circle of the same family, and no radius/axis can be re-derived from vertices alone; it is refused as `CadLinkedEditError::Unrepresentable(<edge or face id>)`, surfaced as `cad.link.edit-refused`, instead of leaving a curve that disagrees with its vertices. Arcs of the bundled geometry are stored as circle curves bounded by their end vertices, so a rigid move of the whole arc works and an end-point drag is refused.
- Compile risks checked against the real signatures: mutation submodules (`move_vertex`, `replace_curve`, `replace_surface`) are `pub mod` with `pub use component::*`; `ChildEmitPreparation::of_owned<S, M>(slot: impl Into<String>, child_id: impl Into<String>, Vec<M>)` needs `M: SemanticMutation<S> + OpBinary + RetireOwned` (the same bounds `with_genesis` uses for `SemioBrepMutation`); `DslValue::{get, as_str, as_array, as_object, object, float}` have the signatures the code assumes; `typed_read` returns `SnapshotReadRef<S>` dereferencing to `S` (as `CadComposedPane::compose` already uses it); `Emit.events: Vec<AppEvent>` with public `kind` and `payload`; `semio_plugin::{FaultOrigin, FaultCode}` exist (used in `command-from-action`).
- Tests added: `brep-bridge-unit` (`a_geometry_born_as_topology_reads_back_unchanged`, `the_overlay_shows_a_moved_topology_in_its_geometry`, rigid circle/cylinder translation, deforming refusal, untouched round brep) and io `every_bundled_forest_pane_is_topology_backed_with_its_scene_geometry`.

### Additional Rust files changed in this iteration

- `🧬️schema/💡️inferences/🧱️brep-bridge/🦀️.rs` (`brep_leaves_of_edit` Result, curved kinds, `brep_of_geometry`, `overlay_brep_on_geometry`), `🔗️linked-edit/🦀️.rs` (`Unrepresentable`), `🧪️tests/🔬️brep-bridge-unit/🦀️.rs`
- `🧬️schema/📸️snapshot/🦀️.rs` (`cad_pane_topology_child_id`, `cad_named_pane_topology_child`)
- `🧬️schema/💡️inferences/🖥️scene-compute/🦀️.rs` (forest document declares topology children)
- `🚪️io/🗺️geometry-import/🦀️.rs` (`cad_bundled_pane_topology`, genesis pack, compose overlay), `🚪️io/🧪️tests/🔬️dwg-import/🦀️.rs` (test)
- `✏️editor/🧰️kit/🦀️.rs` (topology fallback for derived objects, pane labels of topology children)

### Limitations

- Bundled faces are planes only (`CadPlaneSurface` has no radius), so bundled topology has planar faces; curved surfaces appear only in user-built or imported topology children.
- TypeScript has no brep children (its geometry model is the hashed `Model`); the shared fixture covers the geometry-level behaviour of both engines, the topology persistence is Rust only.
- Rust compile is unverified (no cargo here); existing fixtures that enumerate the forest document's `breps` (none found in the Rust tests; the sqlite snapshot test round-trips whatever the document declares) may need the four topology children added.
