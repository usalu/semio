# Mounted cancellation with an owned DXF chunk

The optional Cargo-neutral review bim-dxf-owned-cancel-layer-review.json has SHA-256 7093603b9d09da202560531d17f313050a98a8bed2f4544650b151c3b55c6b8a. It follows the frozen and staged base, sheet-draft-1625, 1739, mounted DXF cancellation, inflate history limit, and tooling projection layers. Run 20261230T183503857Z-5886-81y9d8 independently checked all four exact source preimages against that staged chain, including the mounted and integrated history layers, plus review schema, protected paths, postimage hashes, SQLite selection and Rust syntax. The future sealed parent must still revalidate those preimages.

The test-only layer adds feature-gated read-only accessors on SheetVectors and SheetsExportWork, extends the existing cancellation helper to admit a predicate over the actual work owner while preserving its prior wrapper, and adds mounted_dxf_cancel_while_decoded_chunk_is_owned. The test reuses the already staged dxf-cancel fixture/schema and the existing house underlay fixture. It waits until the mounted writer owns ChunkLoading and the reported stage is the DXF reference stage, then the existing OriginalJobFixtureCaller helper cancels, checks no download, closes the work and verifies terminal emptiness. This assertion is stronger than counting stage reports; the state probe observes loading ownership, not the exact raw capacity or a physical release receipt.

Run 20261230T183216741Z-97462-2466gg compiled the exact two accessors and staged four-unit SheetVectors logic with model, replay and retirement stubs and observed a mock loading owner through the mounted facade. AJV validated the reused neutral fixture and Lodash checked the state-selection predicate in the layer check. These are structural and stubbed proofs; the actual mounted fixture, macro expansion, Cargo compilation and cancellation test have not run. In particular, they do not prove that the real fixture reaches the observed state within the helper's 64-turn limit.

The source is mounted in semio-s-artifact-bim-model-export-commands and re-exported by bim. The test belongs to semio-s-artifact-bim-model-families-tests. Exact staged manifest objects show families-tests enables bim/testkit; bim/testkit enables export-commands/testkit; export-commands/testkit enables sheets/testkit. Consequently the feature-gated accessors are expected to be visible for this native test without a new feature or manifest change. Cargo feature resolution and typechecking remain unrun.

After this optional layer has been closed against a published candidate source, verify its receipt/root and execute:

```sh
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --manifest-path '<ROOT>/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml' -p semio-s-artifact-bim-model-families-tests --lib 'editor::bim::commands::export_sheets::tests::mounted_dxf_cancel_while_decoded_chunk_is_owned'
```

Require one executed test, not a zero-test success. No release runner was edited. This test-only seam does not budget, segment, or otherwise change the synchronous release of the raw buffer (whose logical size is at most 1 MiB); a complete fix still requires effect and owner-retirement propagation through normal completion, cold and mounted cancellation and failure paths, with a paged or otherwise accounted backing.

Proof pins:

- bim-dxf-owned-cancel-layer-check.mjs: ce9339b5d4a2b15d596679c391f0a7bd9746cafac1f97d0e21435711b2e542ad
- bim-dxf-owned-cancel-accessor-proof.mjs: 713e1fcd1be2e6f4ec68e957751b674f43b71a14ba7b1fdc232585e3e4b7048a
