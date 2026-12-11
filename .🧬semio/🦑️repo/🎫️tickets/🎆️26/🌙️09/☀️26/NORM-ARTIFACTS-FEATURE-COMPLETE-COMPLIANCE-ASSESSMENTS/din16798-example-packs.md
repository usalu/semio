# DIN EN 16798 Example Packs

All three authored DSL zone tables now end in unoccupied-ventilation:REC and hourly-comfort:REC; their sample rows leave hourly comfort absent. Compliant-office and noncompliant-office each have one existing pack (595 and 605 bytes at inspection); residential-method3 has no committed pack. The current pack bytes were not modified or verified against the new schema in this investigation.

The production test 📚️examples/🧪️tests/🗜️pack-twins/🦀️.rs decodes every DSL with decode_din16798_dsl, re-encodes each existing pack with encode_din16798_pack, and checks its decoded document and byte-canonical encoding. SEMIO_UPDATE_GOLDEN=1 enables its existing pack regeneration. The managed package-specific cargo test using this switch exited 2 before compilation with stale-binary-contract: the installed repo does not match the current capacity policy and its reinstall is running. An independent repo semio convert --help attempt also failed because the repo MCP front Cargo path has no manifest. No current-schema production codec could be run through a supported route.

Recovery: restore a compatible verified repo installation and coherent MCP crate, then run the scoped examples test with SEMIO_UPDATE_GOLDEN=1 through repo Cargo; rerun it without the switch to verify both packs decode to their DSL and re-encode byte-identically. Inspect the managed command result and live pack changes before reporting completion.

```sh
SEMIO_UPDATE_GOLDEN=1 repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/📦️packages/🦀️rust/Cargo.toml" -p semio-s-artifact-norm-din16798-examples --lib every_pack_and_json_twin_equals_the_dsl_document_of_its_example
```

## Retry on 10 December at 15:27 UTC

The managed example-pack producer again reported that the installed repo does not match the checkout contract. No verified current-schema pack regeneration was observed.
