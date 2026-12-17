# Framework decoder owner convergence — 2026-12-17

Concrete decoder retirement controls, continuation/frame types and extension traits now use semio-framework-value-native-decoding. The actual NativePreparedDecodeControl contract remains in the standalone retirement contract; its decoder owner and job test dependencies were not altered here. Strict's five decoder owner files and job files were excluded. No lockfile was edited.

## Rust files

- `🌱️value/♻️retirement/🔗️arc-custody/🧪️tests/original-loan.rs`
- `🌱️value/🔗️read/🏗️birth/🧪️tests/decoder.rs`
- `🌱️value/🔗️read/🏗️birth/🧪️tests/sparse.rs`
- `🎒️pack/🔤️json/📥️decode/🧳️receiving/🦀️.rs`
- `🎒️pack/🔤️json/📥️decode/🧳️receiving/🧪️tests/🧰️support/🦀️.rs`
- `🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique/🎟️source/🦀️.rs`
- `📡️replication/🎮️mutation/🧳️retained/🔺️diff/🦀️.rs`
- `📡️replication/🎮️mutation/🧳️retained/🔺️diff/🫴️receiving/🧪️tests/same-source-cases.rs`
- `📡️replication/🎮️mutation/🧳️retained/🔺️diff/🫴️receiving/🧪️tests/same-source.rs`
- `📡️replication/🔗️causal/🔀️transition/🔁️fold/🏗️birth/🎟️original/🦀️.rs`
- `🚪️io/⏱️control/🛫️snapshot/🧪️tests/authority.rs`
- `🚪️io/⏱️control/🦀️.rs`
- `🚪️io/⏱️control/🧪️testing/🦀️.rs`
- `🚪️io/⏱️control/🧪️tests/🦀️.rs`
- `🚪️io/🪶️sqlite-snapshot/🔁️transfer/🫴️receiving/🧪️tests/🦀️.rs`
- `🧪️test/🛬️original-snapshot-owners/🦀️.rs`
- `🌱️value/🛬️decode/♻️retirement/🧪️tests/🦀️.rs`
- `🌱️value/🛬️decode/🏭️construction/📦️effect/🧪️tests/original-effect.rs`
- `🌱️value/🛬️decode/🏭️construction/📦️effect/🧪️tests/producer_reply.rs`
- `🌱️value/🛬️decode/🏭️construction/🧳️slots/🧪️tests/owner.rs`
- `🌱️value/🛬️decode/📦️handoff/🦀️.rs`
- `🌱️value/🛬️decode/📦️handoff/🧪️tests/driver.rs`
- `🌱️value/🛬️decode/📦️handoff/🧪️tests/retirement.rs`
- `🌱️value/🛬️decode/📦️handoff/🧪️tests/terminal.rs`
- `🌱️value/🛬️decode/🔁️ledger/🧪️tests/🦀️.rs`
- `🌱️value/🛬️decode/🛂️allocation/🧪️tests/🦀️.rs`
- `🌱️value/🛬️decode/🧳️owned/🌳️value/⚠️refusal/🦀️.rs`
- `🌱️value/🛬️decode/🧳️owned/🌳️value/🧪️tests/source-custody.rs`
- `🌱️value/🛬️decode/🧳️owned/📥️default/👯️pair/🦀️.rs`
- `🌱️value/🛬️decode/🧳️owned/📥️default/🔢️array/🦀️.rs`
- `🌱️value/🛬️decode/🧳️owned/🔗️sealed-shared-receiver/🧪️tests/source-bank.rs`
- `🌱️value/🛬️decode/🧳️owned/🪡️field/🦀️.rs`
- `🌱️value/🛬️decode/🫴️recipient/🎟️work/🧪️tests/🦀️.rs`
- `🌱️value/🛬️decode/🫴️recipient/🔁️continuation/🧪️tests/🦀️.rs`

## Package dependencies

- `semio-framework-value-read` — `🌱️value/🔗️read/📦️packages/🦀️rust/Cargo.toml` — decoder already declared; removed retirement
- `semio-framework-value-native-shared-slots` — `🌱️value/🛬️decode/🏭️construction/🧳️slots/📦️packages/🦀️rust/Cargo.toml` — decoder already declared; removed retirement
- `semio-framework-value-native-shared-field` — `🌱️value/🛬️decode/🏭️construction/🪡️field/📦️packages/🦀️rust/Cargo.toml` — decoder already declared; removed retirement
- `semio-framework-value-native-decode-handoff` — `🌱️value/🛬️decode/📦️handoff/📦️packages/🦀️rust/Cargo.toml` — decoder already declared; removed retirement
- `semio-framework-value-native-decoding-tests` — `🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/Cargo.toml` — decoder already declared; removed retirement
- `semio-framework-value-native-default` — `🌱️value/🛬️decode/🧳️owned/📥️default/📦️packages/🦀️rust/Cargo.toml` — decoder already declared; removed retirement
- `semio-framework-value-native-owned` — `🌱️value/🛬️decode/🧳️owned/📦️packages/🦀️rust/Cargo.toml` — decoder already declared; removed retirement
- `semio-framework-value-native-receiver-protocol` — `🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/Cargo.toml` — decoder already declared; removed retirement
- `semio-framework-pack-json-output-receiving` — `🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique/📦️packages/🦀️rust/Cargo.toml` — replaced retirement with decoder
- `semio-framework-pack-json` — `🎒️pack/🔤️json/📦️packages/🦀️rust/Cargo.toml` — replaced retirement with decoder
- `semio-framework-pack-json-tests` — `🎒️pack/🔤️json/🧪️tests/🥣️companion/📦️packages/🦀️rust/Cargo.toml` — replaced retirement with decoder
- `semio-framework-replication-retained` — `📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/Cargo.toml` — decoder already declared; removed retirement
- `semio-framework-replication-retained-diff` — `📡️replication/🎮️mutation/🧳️retained/🔺️diff/📦️packages/🦀️rust/Cargo.toml` — replaced retirement with decoder
- `semio-framework-replication-history` — `📡️replication/🔗️causal/🔀️transition/📦️packages/🦀️rust/Cargo.toml` — replaced retirement with decoder
- `semio-framework-io-control` — `🚪️io/⏱️control/📦️packages/🦀️rust/Cargo.toml` — replaced retirement with decoder
- `semio-framework-io-control-testing` — `🚪️io/⏱️control/🧪️testing/📦️packages/🦀️rust/Cargo.toml` — replaced retirement with decoder
- `semio-framework-io-control-tests` — `🚪️io/⏱️control/🧪️tests/📦️packages/🦀️rust/Cargo.toml` — replaced retirement with decoder
- `semio-framework-io-sqlite-snapshot-tests` — `🚪️io/🪶️sqlite-snapshot/🧪️tests/🌅️companion/📦️packages/🦀️rust/Cargo.toml` — replaced retirement with decoder
- `semio-framework-test-original-snapshot-owners` — `🧪️test/🛬️original-snapshot-owners/📦️packages/🦀️rust/Cargo.toml` — replaced retirement with decoder

A read-only path audit confirmed all 19 changed manifests' direct decoder paths resolve to semio-framework-value-native-decoding. The remaining non-job framework source reference to the retirement crate is the decoder owner’s genuine NativePreparedDecodeControl re-export. This is not a Rust compile; the shared decoder repair and exact lock stanzas must be validated together.
