# Nest 3D Pack metadata

The 3D artifact uses a handwritten semio envelope around `encode_pack_value`, whose payload is the Pack value bridge’s single field 1 of shape Value. It is not the fieldwise DSL-record representation used by 2D. Its former protocol described a different magic and header/footer. The protocol now describes the actual outer framing, and `ArtifactPack::authored_pack_protocol` includes both that protocol and the authored 3D snapshot schema so the metadata fingerprint covers the document structure. The existing encoder, decoder and native paths were not changed.

`nest3d-pack-metadata.py` passes an independent Python `struct`/SHA-256 fixture for framing, schema identity and fingerprint sensitivity. A Rust unit test was added for the actual encoder envelope and published metadata, but has not been compiled or run. The fixture is not proof of actual component descriptor execution.
