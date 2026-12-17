# EN1993 prebuilt producer audit

The repository pack CLI has `from-dsl --schema ... --out ...`, but its source registry only resolves the demonstration schemas `sample` and `note`. It does not link the EN1993 app or its `ArtifactPack` implementation, and therefore cannot produce the EN1993 canonical document. The actual EN1993 `encode_en1993_pack` delegates to the EN1993 snapshot `ArtifactPack` implementation. The previously built test binary lacks the selected-example and exact preimage guard and writes its compiled-in asset path directly, so it is not a suitable staged publication path. No alternative prebuilt canonical one-pack mechanism was established.

`repo semio --help` and `repo semio convert --help` route to `cargo run -p semio-os-kernel --features native-bin` even for help. Both were cancelled before producing output; they are not established gate-preserving prebuilt routes. The guarded producer must wait for the repository disk gate.
