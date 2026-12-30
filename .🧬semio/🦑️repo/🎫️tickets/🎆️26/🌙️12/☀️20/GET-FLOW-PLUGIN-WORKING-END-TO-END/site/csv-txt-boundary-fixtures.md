# CSV–TXT boundary: test-first preparation

No production sources or locks changed; no build was started. Fixtures are proposed laws and do not yet execute the two repository conversion leaves. `csv-txt.schema.json` and `csv-txt.cases.json` contain six language-neutral CSV text/row/canonical-text examples: headers, Unicode and CRLF, commas and escaped quotes, a quoted line break, empty field with missing final newline, and the empty document. The fixture checks value-level records and canonical output, not `CsvField.quoted`, diagnostics, cancellation, DSL envelopes, or arbitrary malformed input.

`csv-txt-check.ts` uses installed third-party Ajv and d3-dsv independently: it validates the schema, parses the inputs to the expected rows and prints those rows to the expected canonical body. All six pass. It does not call either repository converter, so this is not yet a production parity result. A future native test must feed the same fixture through actual TXT snapshot → CSV snapshot → TXT snapshot using both real converter entry points and explicitly check header metadata, quote flags, DSL body, diagnostics and custody where relevant. It should preserve the existing independent CSV file-route tests rather than count them as bridge coverage.

`csv-txt-graph.py` independently reads the captured Cargo graph at `/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs/wEqpfEj/l/unit-graph-release-00-lean.json`, verifies the six exact CSV parents of full TXT and the current Flow reachability, then **virtually** removes those edges. This check passed: full TXT and `semio_s_artifact_stdio_txt_tests` become unreachable, and the TXT schema remains reachable through other edges. This is a hypothetical cut of the existing graph, not a Cargo metadata result after a change, a runtime binary-size measurement, or an assertion that the eventual dependency mutation compiles.

Run from workspace root with the installed repo binary:

```text
repo tools exec --light bun -- <ticket-site>/csv-txt-check.ts
repo tools exec --light python -- <ticket-site>/csv-txt-graph.py
```

For the precise workspace and six manifest paths, package identities, graph and lock ownership see `flow-txt-tests-dependency-audit.md`. In captured source the only two literal full-TXT references in the CSV tree are the import/export leaves under `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/🚪️io`, both using only `TxtSnapshot`; CSV mutations mirror mounts them at lines 82 and 103. The full TXT facade exports the same schema-owned snapshot (`🔤️txt/🦀️.rs:17,69`, TXT schema package `🦀️.rs:9`). The production change should be one coordinated batch: switch those leaf imports and the actual mounting mutations crate to the canonical TXT schema dependency, and remove the other five only after confirming their complete source/build-script/test closures. Keep snapshot type identity and the conversion logic unchanged.

Lock updates must use the repository lock/source-preparation owner, not hand-edited lock entries. Both held hub and CSV locks include these edges; the wider captured inventory includes 68 workspace locks mentioning CSV but that count is not the affected lock set. Derive the exact affected workspace roster and synchronize it as one coordinated batch through that owner, then verify every updated lock and the real selected Cargo native/WASI dependency graphs, and run the real conversion/parity tests when the active compiler allows. The captured active release and frozen source remain untouched.

## Maintained typed-carrier regression

The CSV mutations crate now mounts one `#[cfg(test)]` law at its own library root. It reuses the existing language-neutral CSV cursor fixture, with no copied source, fixture duplication, manifest or lock change. The law invokes the real `deserialize_text`, `serialize`, `deserialize`, and `serialize_text` owners; it compares all fixture row values and quote flags, header metadata, the typed TXT carrier body, and the CSV snapshot after both carrier and text roundtrips. The current TXT `ArtifactDsl` is plain text, so the test deliberately accepts a plain body rather than inventing an envelope rejection. For fixture cases marked `oracle`, the existing `csv 1.4.0` dev dependency independently reads the encoded carrier. Permissive cases retain their authored expected results without claiming external parser agreement. The test does not introduce a direct TXT-facade import, so the proposed schema-owned dependency cut need not preserve an extra test-only facade edge.

Read-only `d3-dsv` independently agreed on the three oracle-marked existing cursor cases (`20261229T222813396Z-52545-wfwjtj`); the separate prior six-example Ajv/d3 corpus passed `20261229T222853442Z-58762-znrpfy`. These are fixture checks only. The new Rust law and its `csv` reference have **not** been compiled or run. The include path resolves to the existing fixture, and TOML inspection confirms `csv` and `serde_json` are already declared (`20261229T222826670Z-54586-aal6rw`). Native type/trait resolution and the full physical source boundary remain unverified.

After compiler capacity is available, the normal exact test route from the repository root is:

```text
repo test-rust semio_s_artifact_stdio_csv_mutations::txt_carrier_tests::txt_carrier_roundtrip_preserves_csv_records_and_quoted_flags
```

The explicit Cargo-owner route is `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path=✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.toml -p semio-s-artifact-stdio-csv-mutations --lib -- txt_carrier_tests::txt_carrier_roundtrip_preserves_csv_records_and_quoted_flags --exact`. Both are source-derived and unrun; verify the selected test actually ran, and use an owned source receipt containing this test and fixture. The active frozen d5 source does not include them.
