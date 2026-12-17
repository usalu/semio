# DIN EN 16798 Example Audit

## Observed facts

The DIN 16798 assets directory contains three authored DSL examples: compliant office, noncompliant office and residential method 3. Each sets its entire `inspection-evidence` record to `_`. The first two have a `.pack.semio` twin; the residential example has no pack. The DIN artifact subtree has no authored `.sql.semio` or `.spr.semio` example; the `.sql` file in the SQLite snapshot module is the physical schema. The four distribution fields are optional members inside the inspection record, and the snapshot's value decoding declares defaults for them.

The examples package mounts three evaluation tests and the `pack_twins` test. That twin test decodes each DSL, checks every present pack against its corresponding decoded document, and checks canonical pack re-encoding. Its explicit `SEMIO_UPDATE_GOLDEN=1` mode writes packs; normal operation does not. Exact targeted native verification, without that environment variable, is:

```sh
repo test-rust --language=en semio_s_artifact_norm_din16798_examples::pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example
```

This invokes the repository scheduler and a focused Rust test; it was not run during this audit. No native compiler or archive regeneration was run. No law was found requiring a generic pack to equal an SPR byte stream, and the DIN subtree has no SPR twin to compare. For the new distribution record independently, the prior focused TypeScript SQLite test passed 28 tests and 157 assertions; the independent SQLite schema witness passed nine cases and rejected an invalid state. Those are evidence for the feature's SQLite behavior, not a substitute for the native DSL/pack twin test. See `📓️din16798-distribution-evidence-implementation.md`.

## Assessment and uncertainty

Because all three examples omit the whole inspection record, the optional nested fields do not require new example observations. No SQL example requires regeneration. The two pack twins are expected to remain unchanged, but their current decoding and canonical re-encoding have not been verified by the native test; run the command above before asserting that. The source does not establish a general byte equality relationship between `.pack` and `.spr` formats.
