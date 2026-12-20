# Picker Archive Authority Mismatch

Native cut `57e98ca10e90` passes a seventh `Some((mounted.operation.operation, id, mounted.canonical_revision, picker.source))` argument to `EnvelopeJobs::begin_document_archive_load`, whose live and locally available frozen forms take six arguments. The mounted caller checks picker source and current generation/revision before admission, and consumes a committed frontier on completion. The envelope registry currently retains only the operation id and merge state; the `ActiveDocumentArchiveLoad` owner has no slot for the extra tuple. Other app and members routes use the six-argument API.

No verified owner contract establishes how the extra authority must be retained, validated during maintenance, or retired. Adding an ignored argument or dropping it would not preserve its semantics. Peer read could not acquire capacity and was cancelled. No product file was changed for this mismatch; an authored peer or the authority contract is required before a safe coherent repair.

## Implemented live ownership

The picker tuple is retained in the active archive owner. Admission checks matching mount and registry operation, original Source and non-merge/non-paged lane; repeat admission compares the same tuple. Maintenance checks the captured base revision until replacement begins. The mounted picker compares the exact retained tuple before polling or acknowledging. Ordinary members callers supply None. No Rust tests or compiler were run for this new behavior; a neutral fixture and behavioral test remain needed. The principal risk is whether maintenance can legitimately alter the source revision before replacement begins. Both coordinated builds must verify compilation and behavior.

Changed SHA-256 values at repo run `20261220T172321387Z-68001-ztnn3i`:

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs`: `1d593852b7a6919b59a5704d5ad849ba1e71b114151f257da199f55ff0764ef3`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🦠️envelope-jobs/🦀️.rs`: `38f111aec0de03332e53145c6953b4806c7ed68e9987af965886d5a24779e97e`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs`: `73b6f734a22d3bd5789939e215a2b5fb58ded339ec5a6a8832246cd5ea63fc9d`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/📥️staging/🗃️document-load/🦀️.rs`: `a12843a5a663278b591882e2ba619921cebc6e77f8a5f84acf3b970af1b6c75c`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`: `0c482c8740dcdea3399547c17c0e3fa6f2c21827032e606a2b2e2a76805ec953`

The Source binding and newly reserved mounted operation are independent. Removed the unsupported equality between them; `source.matches(cx)` and mount/registry id matching remain, along with exact tuple retention and reconciliation. Updated envelope-jobs SHA-256 `9255f25c7b111e69b8558f70e30c5a721156e98bc6fa9b3ffa157bea9797779e`, run `20261220T172506071Z-71873-t21esv`, supersedes the earlier envelope hash.

A neutral five-case fixture is at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🦠️envelope-jobs/🧪️tests/picker-authority.json`. SQLite independently evaluated its rules (run `20261220T172639163Z-75488-30bls0`), including differing valid mount/source identities and stale revision. This model does not exercise Rust; no existing archive admission test with a StepContext was found in the envelope test tree, so a direct integration test remains outstanding.
