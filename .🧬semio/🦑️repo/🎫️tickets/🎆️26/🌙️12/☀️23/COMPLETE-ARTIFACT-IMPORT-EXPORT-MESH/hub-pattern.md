# Hub edge pattern (typed `IoEntry`)

Status: API written; its first type check is still pending (the cargo lane pool is waiting for disk room). `report-hubs-geometry.md` says when it has passed.

## API

- `semio_plugin::serializer_io_entry_of::<S: ArtifactSerializer>() -> IoEntry` (direction `Export`, `S::FROM` -> `S::INTO`).
- `semio_plugin::deserializer_io_entry_of::<D: ArtifactDeserializer>() -> IoEntry` (direction `Import`, `D::FROM` -> `D::INTO`).
- Bounds: `From`, `Into` implement `pack::snapshot::ArtifactPack`. Both payloads are `IoPayload::Binary` snapshot packs. Cancellation is checked before decode, convert and encode.
- Traits: `const FIDELITY: IoFidelity` (defaults to `Lossy`; declare more only when a test proves it) and `serialize_noticed` / `deserialize_noticed` returning `Noticed<Into>`. Every `Notice` becomes a warning diagnostic on the `IoOutcome`. Override the noticed method when anything is dropped or changed.
- `semio_s_artifact_stdio_semio_base::semio_io_conversion![row, row, ...]` defines the direction module's `entries()` and `CONVERSION` (`declare` -> `ArtifactDeclarationBuilder::io_entries`, `register` -> `io_register`). Rows may carry `#[cfg(feature = "...")]`.
- A declared edge must have one side in the declaring artifact.
- Composed artifacts (`object`, `kit`, flow, cad panes ...): see `contract.md`; imports use `deserializer_entry_composed`, not these constructors.
- Format artifacts own the `framework.io.binary` / `framework.io.text` carrier edges; hub leaves only go snapshot to snapshot.

## Worked leaf

`<subset>/🚪️io/📤️export/🧵️serializers/🗿️artifacts/<format>/<standard>/✳️any/🦀️.rs`:

```rust
use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_framework_io_schema::IoFidelity;
use semio_plugin::ArtifactSerializer;

pub struct SemioMeshToStl;

impl ArtifactSerializer for SemioMeshToStl {
    type From = SemioMeshSnapshot;
    type Into = StlSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        /* unchanged conversion */
    }

    async fn serialize_noticed(from: &Self::From) -> Result<Noticed<Self::Into>, store::PackError> {
        let mut out = Noticed::plain(Self::serialize(from).await?);
        if !from.materials.is_empty() {
            out = out.with(Notice::new("semio.mesh-stl.materials-dropped", &[("count", from.materials.len().to_string())], "Materials were dropped: STL has none.", "Materialien wurden verworfen: STL kennt keine."));
        }
        Ok(out)
    }
}
```

The leaf crate needs `semio-framework-diagnostic` (notices) and `semio-framework-io-schema` (`IoFidelity`) in its `Cargo.toml`.

Direction module (`<subset>/🚪️io/📤️export/🦀️.rs`), replacing the old `entries()` / `declare` / `register`:

```rust
use semio_plugin::serializer_io_entry_of;

semio_s_artifact_stdio_semio_base::semio_io_conversion![
    serializer_io_entry_of::<serializers::artifacts::stl::v_ascii::any::SemioMeshToStl>(),
];
```
