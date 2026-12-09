# durable-group source boundary

Failure: `semio-os-store-durable-group exceeds its source boundary before the compiler: 7 of 32 files, 268028 of 262144 bytes` (hub `cad-convergence-laws`).

## Cause

The counted closure of a unit is the lib entry plus every `#[path]` module that its cfg admits. The seven files are the lib entry and six `#[path]` modules, and their sizes add to exactly 268028 bytes:

| file | bytes |
| --- | --- |
| `🦀️.rs` | 16953 |
| journal record and snapshot capture | 22229 |
| map commit recovery hosts and assembly owners | 19544 |
| map assembly open and recovery steps | 92435 |
| map assembly commit and publication steps | 73358 |
| map assembly recovery completion | 35400 |
| three-member decision operations, codecs and testing (feature `durable-group-testing`) | 8109 |

Without the feature-gated testing module the closure is 259919, under the 262144 limit. The kernel (and so every hub crate) turns on `durable-group-testing`, which admits the eighth module, so the hub laws unit went over. No limit changed and the sources are unchanged since Dec 2; the testing feature was simply the margin. I did not trace why the previous hub runs did not enable it.

## Split

The production modules cannot move out: they are inherent `impl` blocks on types defined in sibling modules, and Rust only allows inherent impls in the defining crate. The testing module is a leaf, so it became its own crate:

- New crate `semio-os-store-durable-group-testing` (project `@semio-tech/os-store-durable-group-testing-rs`) at `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️testing` (`🦀️.rs` plus `📦️packages/🦀️rust`). It holds `durable_owned_group_journal_test_record` and `durable_owned_group_journal_test_record_from_edits`. The file moved; the `use super::*` became explicit imports and the feature gates went away (the crate is the gate; it depends on the wire crate with `durable-group-testing`).
- The lib no longer declares the module, its `pub use` or the feature-gated wire import. Its `durable-group-testing` feature stays as the forward to the wire feature, so kernel and companion feature lists are unchanged.
- No re-export shim: the six call sites in `db_artifact` (unit laws and the `durable-journal-underfunded` integration test) call `semio_os_store_durable_group_testing::durable_owned_group_journal_test_record` directly, via a new dev-dependency.

Closure afterwards: lib 259919 bytes in 6 of 32 files with the feature on; testing crate 1 file.

## Wiring

Root `Cargo.toml` members, `Cargo.lock` (new package, `db-artifact` dependency), `📋️build-owners.json`, the new `📋️project.json` and `Cargo.toml`, and the `db_artifact` dev-dependency and call sites.

## Margin

2225 bytes under the limit with the testing feature on. A later growth of the three `map-assembly` modules needs a structural split of those types; they cannot be cut by moving files alone.
