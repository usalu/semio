# Peer framework lock check

Repo run 20261229T132916184Z-60620-2r27fr checked the complete framework workspace against peer framework lock 8e426695c7f990936dcbd061fa38e08d453e8dcd7e36675270d90df969c6c6ba. The existing lockCheckV1 returned 21 findings, so the checked-live receipt was not created and no md or c10 test was dispatched. The checker did perform a second capture, but its refusal evaluates findings before comparing the two cuts; this run therefore does not prove before/after stability.

- dependency: semio-ui-scene -> serde — 🧰️framework/🔨️modules/🖱️ui/🎬️scene/📦️packages/🦀️rust/Cargo.toml
- member: semio-framework-typology — 🧰️framework/🔨️modules/🌳️typology/📦️packages/🦀️rust/Cargo.toml
- member: semio-framework-graph-workbench — 🧰️framework/🔨️modules/🕸️graph/🃏️workbench/📦️packages/🦀️rust/Cargo.toml
- member: semio-framework-graph-query-engine — 🧰️framework/🔨️modules/🕸️graph/🗣️dsl/⚡️executor/⚙️engine/📦️packages/🦀️rust/Cargo.toml
- member: semio-framework-graph-syntax — 🧰️framework/🔨️modules/🕸️graph/🗣️dsl/🌳️ast/📦️packages/🦀️rust/Cargo.toml
- member: semio-framework-graph-language-service — 🧰️framework/🔨️modules/🕸️graph/🗣️dsl/🔎️analysis/📦️packages/🦀️rust/Cargo.toml
- member: semio-framework-graph-plan — 🧰️framework/🔨️modules/🕸️graph/🗣️dsl/🗺️plan/📦️packages/🦀️rust/Cargo.toml
- member: semio-framework-graph-functions — 🧰️framework/🔨️modules/🕸️graph/🗣️dsl/🧮️functions/📦️packages/🦀️rust/Cargo.toml
- member: semio-framework-graph-source — 🧰️framework/🔨️modules/🕸️graph/🗣️dsl/🧲️source/📦️packages/🦀️rust/Cargo.toml
- member: semio-framework-graph-projection — 🧰️framework/🔨️modules/🕸️graph/🪞️projection/📦️packages/🦀️rust/Cargo.toml
- dependency: semio-os-store-backbone -> semio-framework-replication-wire-core — 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/📦️packages/🦀️rust/Cargo.toml
- dependency: semio-os-store-operation-wire -> semio-framework-replication — 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️operation-wire/📦️packages/🦀️rust/Cargo.toml
- dependency: semio-os-store-operation-wire -> semio-os-vcs — 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️operation-wire/📦️packages/🦀️rust/Cargo.toml
- member: semio-framework-contribution-store — 🧰️framework/🔨️modules/🧩️contribution-store/📦️packages/🦀️rust/Cargo.toml
- dependency: semio-framework-expression -> semio-framework-value-control-contract — 🧰️framework/🔨️modules/🧮️expression/📦️packages/🦀️rust/Cargo.toml
- dependency: semio-framework-expression -> semio-framework-value-clone-source — 🧰️framework/🔨️modules/🧮️expression/📦️packages/🦀️rust/Cargo.toml
- dependency: semio-framework-expression -> semio-framework-value — 🧰️framework/🔨️modules/🧮️expression/📦️packages/🦀️rust/Cargo.toml
- dependency: semio-framework-expression -> semio-framework-value-native-owned — 🧰️framework/🔨️modules/🧮️expression/📦️packages/🦀️rust/Cargo.toml
- dependency: semio-framework-expression -> semio-framework-value-testing-admission — 🧰️framework/🔨️modules/🧮️expression/📦️packages/🦀️rust/Cargo.toml
- dependency: semio-framework-expression -> semio-framework-value-testing-allocator — 🧰️framework/🔨️modules/🧮️expression/📦️packages/🦀️rust/Cargo.toml
- dependency: semio-framework-expression -> serde_json — 🧰️framework/🔨️modules/🧮️expression/📦️packages/🦀️rust/Cargo.toml

The owner diagnostic prescribes repo cargo --store=shared --configuration=prototype -- generate-lockfile --manifest-path 🧰️framework/Cargo.toml. The targeted managed helper instead uses the source-owned stage-lock protocol update --workspace --offline with the same framework manifest; it checks the resulting complete framework membership before staging. At the subsequent read-only sample, framework Cargo.toml was 3b31ab984f20a5ef3ebdd69edf2f3100384d728d5309a8a516b0de8f1ba7307e, framework Cargo.lock was the same 8e426695…c6c6ba, and root Cargo.lock had independently changed to 3c755b1e21491cd7c1ed4e6c84c99b778601035c74b9af8e38a7ec54446be305. No live lock was edited by this check.
