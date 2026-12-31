# Remodel model test mounts

The snapshot model crate’s cfg(test) modules use serde_json, and its paged-snapshot integration uses both serde_json and semio-framework-test-original-snapshot-owners. The camera-capture integration also uses serde_json. The model manifest now declares those two development dependencies and mounts the two existing test sources alongside region-corners. All three directories under the package test root are mounted.

A language-neutral fixture lists the expected targets and capture facts. The Bun TOML result agrees with the independent smol-toml parser, and Ajv independently validates the capture and paged-scene fixtures. The law failed before the manifest fix and passed afterward (repo run 20261230T180449926Z-60060-o5av2f). Rust compilation and tests were not run; the coordinator owns lock reconciliation. No lockfile was edited.
