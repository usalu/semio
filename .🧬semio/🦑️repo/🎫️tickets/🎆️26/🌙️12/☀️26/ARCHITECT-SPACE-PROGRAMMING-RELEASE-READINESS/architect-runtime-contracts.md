# Architect runtime contracts

Source read: channel 27 build source `~/.l/3f08/c/3e6f931ef89e` (K) and the live tree. Nothing was compiled or run.
References: procedural, flow, trinity, remodel, raster.

Method: every Architect `impl` was compared trait by trait with the framework trait (defaults that refuse, return `None`/empty) and with the methods the five reference plugins override.

## Hooks

| Hook | Framework default | Reached by | Architect before | Now |
|---|---|---|---|---|
| `WindowConfigOwner::store_disposer_birth` | `UnsupportedOwner` | first action of a window partition (`setActiveExample`), window config restore | missing (4 owners, staged 5th) | declared |
| `WindowConfigOwner::native_pair_demands` | `UnsupportedOwner` | `LoadWindowConfig` (reload), stage 0 of the typed pack load | missing | declared |
| `WindowConfigOwner::admit_native_pair` | `UnsupportedOwner` | same | missing | declared |
| `OriginalArtifactPackReceiving` for each window state (`DslReceiving`) | no impl | bound of the two hooks above | missing | implemented |
| `WindowConfigOwner::native_operation_wire` | canonical wire without a receiver | reload of a window config that has history | default | encoded `OpBinary` receiver |
| `ArtifactEditor::build_document_store_owners` | catalog without a replay issuer | reopening a document with edit history, derived history | default | `cold_replay_document_store_owners` |
| `ArtifactEditor::document_store_owners_source_demands` | demand of the bounded catalog | funding of the above | default | cold replay demand |
| `ArtifactViewer` pair of the two above | same | viewer opening an edited document | default | same as editor |
| `ArtifactSqliteSnapshotHost::preflight_sqlite_snapshot_encoding` | `UnsupportedOwner` | only the owner's own encode (no generic framework caller besides a renderer probe) | missing, encode did the same check inline | declared and used by encode |
| `ArtifactNativeSnapshot for ProgramSnapshot` | no impl | native codec entries | added before this audit | unchanged |
| `WindowConfigOwner` `initial_state*`, `build_store_owners`, `build_one_item_preparation_factory`, `build_store_disposer`, `preparation_source_birth` | required | partition birth | present | unchanged |
| Document, config, draft, presence, transient disposers and root retirement factories | partly bounded defaults | instance open and close | present | unchanged |
| Artifact and config one-item preparation factories | `None` | publication lanes `Artifact`, `Config` | present | unchanged |
| Presence and transient one-item preparation factories | `None` | lanes no Architect verb declares | absent | unchanged |
| `child_restore_projection`, `genesis_child_pack`, `Members` | refuse or empty | document load with table children | present | unchanged |
| `child_restore_projection_paid`, `child_restore_row_scoped` (and `_paged`) | `UnsupportedOwner` | composed child queries (only CAD and energy override) | absent | unchanged, unsure |
| `ArtifactStoreSnapshot::native_pack_source` | `None` | composed local-stage open, binary and natural-file export (only remodel, raster override) | absent | unchanged, unsure |
| `ArtifactStoreSnapshot::paged_snapshot_birth_demand`, `admit_paged_snapshot` | `UnsupportedOwner` | paged snapshots (only raster) | absent | unchanged |
| `build_envelope_decode_owner_bundle` | `None` | retained envelope ingress, not `LoadDocument` or archive load | absent | unchanged |
| `interaction_topology` | empty | selection of a `HierarchyProvider::Flat` domain | absent | unchanged, unsure |

## Budgets against the demo

| Budget | Value | Demo need | Verdict |
|---|---|---|---|
| Window `MAXIMUM_PUBLICATION_BYTES` (register, adjacency, report, areas; graph in K) | 1,024 | state Pack and one operation, each far below 300 bytes | enough |
| Graph `MAXIMUM_PUBLICATION_BYTES` live | one item / 8 | positions | enough |
| Window and document verbs raw bytes | 4,096 | names, areas, adjacency are tens of bytes | enough; a patch over 4 KiB or a drag of roughly 90 nodes is refused |
| Decoded items | 32 | small argument objects | enough |
| `max_output_bytes` | 4,096 | `LoadDocument` is an effect, not bounded by it as far as read | unsure |

## Path trace

| Step | Hooks | State |
|---|---|---|
| Start | document/config/draft catalogs, disposers, owner registration, tool proofs | satisfied by reading |
| `setActiveExample demo` | window partition birth (`store_disposer_birth`), `HostOnly` effect `LoadDocument`, child genesis | birth fixed; `LoadDocument` with table children is the first unproven step |
| First render of windows and panels | `render`, `TreeWindows` | no refusing hook |
| Edit name, area, adjacency | retained factory, `Artifact` lane, one-item preparation | satisfied |
| Change register, filter, viewport | `WindowConfig` lane | satisfied |
| Save | document archive, config Pack, window config Packs | no refusing hook |
| Reload | archive load (replay issuer), `LoadConfig` (cold parse), `LoadWindowConfig` (native pair and operation receiver) | fixed |
| Undo | replay issuer in the document catalog | fixed |

## Tests

- `✏️editor/🧪️tests/🔬️window-ownership/🦀️.rs`: every window owner returns `Ok` from the required hooks; the editor catalog installs a replay issuer; one edit applies, undoes and redoes through the real catalog.
- `👁️viewer/🦀️.rs`: the viewer catalog installs a replay issuer.
- The existing runtime law in the same window-ownership file restores window config Packs into a reopened app, so it needs the native receivers; it had evidently not been run against them.

## Only a compile or run can show

- Everything above compiles (derives `DslReceiving` on window states, `AdjacencyKind` became `Copy`).
- Copy and capacity funding of the new receivers inside the mounted policy.
- `LoadDocument` of the demo, child members, browser storage and reload.
- Whether flow and procedural, which also lack the native pair hooks, can restore a saved window config at all.
