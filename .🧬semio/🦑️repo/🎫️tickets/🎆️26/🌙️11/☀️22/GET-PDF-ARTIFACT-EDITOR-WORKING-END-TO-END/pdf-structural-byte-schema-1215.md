# PDF Structural Byte Schema

`pdf_artifact_schema_descriptor` registers `🧬️schema/📸️snapshot/🔣️.json` as the `s.stdio.pdf.1.7` snapshot JSON Schema. `structural_validator_for` resolves that registration. The whole-value editor path converts `DslValue` with `semio_framework_pack_json::from_dsl_value` before `validate_json`; the fragment validator uses the same conversion. This bridge emits intrinsic bytes as base64 strings.

An independent AJV probe demonstrated the previous registered schema rejected strings and accepted byte arrays for document ID halves, packed image samples, embedded-file data, COS strings, COS streams and JBIG2 globals. The registered schema now declares base64 strings for precisely those six fields. Ordinary PDF object arrays remain arrays. A language-neutral fixture and AJV regression cover each before and after shape; the transport test passed 3 tests and 30 assertions with pinned Bun.

The separate generic `validate_intrinsic_with_control` converts bytes to arrays. A search of the stdio plugin tree found no callers of that API; framework-wide callers outside its unit tests were confined to print inference. If PDF adopts that generic API, its projection must be aligned with the registered wire schema. This does not claim a fresh native browser or Rust build.

Source Apply parses JSON through the typed `FromValue` route before emitting the load effect. The shared intrinsic byte decoder accepts canonical base64 input, and the Source round-trip comparison explicitly compares intrinsic octets with their canonical encoded string. The later bounded load receives the reconstructed typed snapshot through the Pack effect.
