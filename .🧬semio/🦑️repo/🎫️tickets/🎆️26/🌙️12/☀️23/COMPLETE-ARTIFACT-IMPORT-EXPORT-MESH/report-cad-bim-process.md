# Report: cad-bim-process (cad only; bim and process were handed over unchanged)

**Nothing below has been compiled or tested.** Builds were held by the coordinator. My one law-test build (`semio-os-kernel`, wrong crate) ended with exit 130 and produced no result.

## Written

### Framework (for everyone)
- `deserializer_entry_composed`, `ComposedDeserializer`, `ComposedSnapshot`, `ComposedMember` in `🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/🧭️io-mechanism/🦀️.rs`; law test in `🚪️io/🧪️tests/🔬️io-mechanism-laws/🦀️.rs`; pattern in `composed-pattern.md`. The coordinator added its two missing Cargo dependencies.

### cad edges (`✏️s/🔌️plugins/📐️cad/.../✳️any/🚪️io/🕸️hubs/🦀️.rs`, registered with `.io_entries` in the cad artifact `🦀️.rs`)

| Edge | Fidelity | Carried | Dropped (diagnostic `s.cad.io.*`) |
|---|---|---|---|
| cad -> brep | Lossy | exact world-space solids, solid id = object id, metres, Z up | hidden objects, references, nodes, typologies, labels, panes, drawings, objects without shape, absent children |
| brep -> cad | Lossy | one shape-pane object per solid, each with its own brep child | shells and faces outside a solid; no typology, label or layer in the source |
| cad -> mesh | Lossy | tessellation at `CAD_TESSELLATION_TOLERANCE` (0.1 m), mesh id = object id | exactness, authoring data, curve-only objects |
| cad -> drawing | Lossy | composed drawing children, plus one layer of edge segments per object lying in a constant-Z plane (world XY, y up) | non-flat solids; several drawings are merged |
| drawing -> cad | Exact | the drawing becomes the composed drawing child | nothing |

Supporting changes: `ArtifactNativeSnapshot` for `CadSnapshot`; `CadComposedPane::compose_from` (same pane composition for viewport and archive); `io` crate depends on `semio-s-artifact-stdio-semio-drawing`, and on `semio-framework-test-original-snapshot-owners` for tests (cad workspace `Cargo.lock` edited by hand); TypeScript `ioEntries` and `🧪️tests/🧫️fixtures/📇️descriptor-parity.json`.

## To run

```
repo cargo --configuration=prototype --store=shared -- test -p semio-os-io --lib -- io_mechanism::laws
repo cargo --configuration=prototype --store=shared -- test -p semio-s-artifact-cad-cad-io --lib -- hubs
repo cargo --configuration=prototype --store=shared -- check -p semio-hub-cad --lib
```
The second crate is in the cad artifact workspace (`📐️cad/🗿️artifacts/📐️cad/Cargo.toml`); if `repo` does not resolve it from the root, run it against that manifest.

## Not verified
- Compilation of all of the above, including whether the cad workspace lock edit satisfies `--locked`.
- That archive member packs hold the current child state (the edges decode each member's pack and do not replay its history).
- Third-party check: the cylinder test compares tessellated volume and bounds against the analytic cylinder; no third-party reader applies to a hub pack.
- Tests cover brep <-> cad, cad -> mesh and drawing round trip with one cylinder. No test for the flat-object outline, the loss diagnostics, or the TypeScript fixture.

## Open
- mesh -> cad, cad <-> cad hub (layers, blocks, entities).
- Editor export commands still do not use the registered edges. The cad export code (`CAD_FORMATS`, `export_solids_as`) was changed by someone else during this session; unify with `CadIntoBrep` / `CadIntoMesh` there.
- The `json` composer rows are still `ComposerEntry`.
- `cad_document_from_mesh` / `cad_bundled_pane_topology` paths were left as they are.
- Committed package descriptor for cad not regenerated (`repo components describe`).
- Each object is shaped in its own kernel, which re-imports the pane geometry per object (quadratic for large panes).
- Imported documents use the parent id `cad`.
