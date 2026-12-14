# 🩹 First Errors of `semio-os-store-durable-group-tests` (tests)

Workspace `Cargo.toml`, revision `tree-20261212T1200`, checked on g1-server at 2026-12-12T19:56:31Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-store-engine-member-group -p semio-os-store-durable-group-wire -p semio-os-store-durable-group -p semio-os-store-durable-group-commit -p semio-os-store-durable-group-testing -p semio-os-store-durable-group-tests -p semio-os-store-member-open-store -p semio-os-store-member-open -p semio-os-store-member-open-tests -p semio-os-store-testing-doubles -p semio-os-store-testing-fixtures -p semio-os-store-testing-prelude -p semio-os-store-tests-05 -p semio-os-store-tests-02 -p semio-os-store-tests-03 -p semio-os-store-tests-04 -p semio-os-store-tests-07 -p semio-os-store-tests-06 -p semio-os-store-tests-08 -p semio-os-store-tests-09 -p semio-os-store-tests-10 -p semio-os-store-tests-01 -p semio-os-store-original-batch-abort-tests -p semio-os-store-space-schema`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../🔬️unit/🗺️map-assembly-and-decision-laws/🦀️.rs:525)

```text
error[E0432]: unresolved import `semio_os_store_canonical_json`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/📦️packages/🦀️rust/../../../🔬️unit/🗺️map-assembly-and-decision-laws/🦀️.rs:525:9
    |
525 |     use semio_os_store_canonical_json::{ArtifactCanonicalJson, ArtifactCanonicalJsonNode, ArtifactCanonicalJsonText};
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_store_canonical_json`
    |
    = help: if you wanted to use a crate named `semio_os_store_canonical_json`, use `cargo add semio_os_store_canonical_json` to add it to your `Cargo.toml`
```
