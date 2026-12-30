# Snapshot 72665adf448a: EPW and DWG repair spot check

Read-only inspection of `/Users/ueli/.l/3f08/c/72665adf448a`; no build, test, or live source edit.

- EPW natural root and unit-test root do not contain the retired capture module/test paths or `EpwPagedCapture`/`EPW_CAPTURE_MAX_BYTES` reexports. The bounded writer source `📄️natural/⏳️writer.rs` exists, and the natural root retains `EpwCaptureBuffer`, `EpwWriter`, and `EpwWriterPosition`.
- AC1024 `DwgOpaqueEntity` has `graphic: Option<Vec<u8>>` with omission for None. Opaque split obtains the main-stream endpoint, calls `read_entity_graphic(..., main_end)`, and stores the resulting Option. `read_bll` reads exactly three bits for the byte count; the graphic reader uses a cloned cursor, checks prefix/body against main end, and commits only after success. Both named native opaque and boundary regressions are present in `📤️export/🧪️tests/➕️extended/🦀️.rs`.
- AC1018 legacy table flags are present in Rust, TS, JSON, GraphQL and protobuf schema markers. The table reader constructs `legacy_table_flags`, both Rust and TypeScript SQLite owners project/reconstruct it, and table writer refusal/flag matching plus native fixture assertions are present.

These are selected code markers in the outer captured source, not a native compile result, independent full round trip, or an attestation of the later browser cut. Typed graphic preservation and full AC1018 output remain separate work.
