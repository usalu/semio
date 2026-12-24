# hubs-geometry report

## Status

Nothing below is compiled or tested yet. The check is waiting on `semio-os-io` (coordinator) and on disk room in the cargo lane pool.

## Foundation (written)

- `ArtifactSerializer` / `ArtifactDeserializer`: `const FIDELITY` (default `Lossy`), `serialize_noticed` / `deserialize_noticed`.
- `serializer_io_entry_of` / `deserializer_io_entry_of` (`🔌️plugin/🚪️io`), pattern in `hub-pattern.md`.
- `ArtifactDeclarationBuilder::io_entries`, committed atomically through `ArtifactAssemblyRegistryPlan.io_entries`.
- `✉️base`: `semio_io_conversion!`, `dropped`, re-exports of `IoEntry`, `io_register`, `IoFidelity`, `Notice`, `Noticed`.

## Edges registered as `IoEntry` (written, unrun)

| Edge | Fidelity | Test |
|---|---|---|
| mesh <-> stl, obj, ply, gltf, dwg | Lossy | round trip, volume (`mesh-export` `edge_tests`) |
| mesh <-> las | Lossy | point set round trip |
| mesh -> png | Lossy | runs, reports |
| brep <-> step | Lossy | faceted solid round trip |
| brep -> mesh (deflection 0.01) | Lossy | volume |
| mesh -> drawing | Lossy | one path per face |
| mesh -> brep | Lossy | solid / open shell |
| cad <-> dxf, dwg, step; model <-> ifc, bcf; animation <-> gltf, mp4, gif | Lossy (default) | none new; no drop diagnostics yet |

## Not verified

- No third-party reader for the file formats: these edges go snapshot pack to snapshot pack; bytes belong to the format artifacts' carrier edges.
- TypeScript mirror, parity fixtures and committed descriptors were not updated.

## Open (not done)

- brep -> drawing, cad <-> drawing, cad <-> brep, model -> mesh / brep, animation -> mesh, object and kit to and from mesh / brep / value.
- `model` elements reference geometry by id only and the snapshot carries none, so model -> mesh / brep has no content to convert unless the model becomes a composed artifact.
- Drop diagnostics for the cad, model and animation file leaves.
- `🔗️conversions/🔣️.json` still has the mismatches in `audit-hubs.md`.
- Composer rows: mesh, brep, cad, model, animation no longer register any. Readers of the old composer graph for these pairs were not searched for.
