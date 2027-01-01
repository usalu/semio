# Scoped backbone origin repair

The shared kernel now retains an optional original operation and admission generation, encoded as canonical decimal strings in serde, DSL values and borrowed JSON; native receiving rejects malformed strings. The old binary cursor refuses a scoped origin because its wire format has no origin field. The WIT schema and both WIT conversions preserve the typed u64 values, and the native host backbone transport accepts the origin explicitly. Reactor and host plain sends updated here use `None`.

`repo tools exec --light node -- <ticket>/backbone-origin-contract.cjs` passed: an independent JavaScript BigInt check validated the neutral fixture bounds and static declarations/conversion links. It does not execute Rust or WIT. Rustfmt attempts entered the capacity queue and were cancelled; no Rust compilation, Rust fixture tests, WIT generation or mounted test was run.

## Files changed

- `🧰️framework/🔨️modules/🎠️kernel/🦀️.rs`
- `🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🎠️kernel/🦀️.rs`
- `🧰️framework/🔨️modules/🎠️kernel/📤️return/📦️content/💌️message/🦀️.rs`
- `🧰️framework/🔨️modules/🎠️kernel/📤️return/📦️content/💌️message/🧪️tests/💌️message/🦀️.rs`
- `🧰️framework/🔨️modules/🎠️kernel/📤️return/📦️content/💌️message/🧪️tests/🧬️backbone-origin.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/📜️effects.wit`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔗️wit-bindings/🔀️conversion/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/⚡️effects/🎛️async-effect-executor/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/⚡️effects/💾️storage-capabilities-backbone-and-metrics/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/⚡️effects/🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧵️shard/🎟️grant/📨️event/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/📤️return-content/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📮️publication/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📮️publication/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📥️folder-load.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🔌️extension-invocation-and-command-ingress/🛑️control-response/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🔌️extension-invocation-and-command-ingress/🛑️control-response/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🧪️tests/📡️wire-effect-round-trip/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🩹️reconcile-drive-and-publication-receipts/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🧪️tests/🔬️shell-fault-frame/🦀️.rs`
- `backbone-origin-contract.cjs` in this ticket.

## Remaining two-field call sites

The following search hits need ownership-aware updates; in particular MCP document egress returns only bytes and must carry the origin through its relay instead of discarding it. Multiline hits can be false positives and should be checked against current live files.

- `🧰️framework/🔨️modules/🎠️kernel/📤️return/📦️content/💌️message/🧪️tests/💌️message/🦀️.rs:101` — `let effect = Effect::SendMessage {`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/📂️documents-and-backbone/🦀️.rs:146` — `semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Shell { instance: target }, payload } if target.0 == instance_name => Some(payload),`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🔎️projection/🦀️.rs:190` — `let semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Shell { instance: addressed }, payload } = effect else {`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🔎️projection/🦀️.rs:206` — `let semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Backbone { uri }, payload } = effect else {`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🔎️projection/🦀️.rs:216` — `let semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Shell { instance: addressed }, payload } = effect else {`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🔎️projection/🦀️.rs:235` — `semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Shell { instance: addressed }, payload } => {`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🧵️document-backbone-egress/🦀️.rs:12` — `let backbone = |uri: &str| semio_framework::kernel::Effect::SendMessage {`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🧵️document-backbone-egress/🦀️.rs:18` — `let shell = semio_framework::kernel::Effect::SendMessage {`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🧵️document-backbone-egress/🦀️.rs:23` — `let topic = semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Topic { name: actor.to_string() }, payload: vec![7, 8, 9] };`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🚀️turn-dispatch-and-pool-runner/🦀️.rs:332` — `if let Effect::SendMessage { target: MessageEndpoint::Shell { instance: target_instance }, payload } = &effect {`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs:730` — `if let Effect::SendMessage { target: MessageEndpoint::Shell { instance: target }, payload } = effect {`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs:616` — `Effect::SendMessage { target: MessageEndpoint::Shell { instance: target }, payload } if target.0 == instance.to_string() => Some((index, payload)),`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🧪️tests/📡️wgpu-document-backbone-effect/🦀️.rs:17` — `Effect::SendMessage {`

The later renderer frame extractors in `🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🚀️turn-dispatch-and-pool-runner/🦀️.rs` and `🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs` were updated to match only `origin: None`, leaving other effects intact. Their earlier search hits above are resolved.

## Additional plugin test patterns

- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/📥️json-import/🦀️.rs`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔭️integration/🎞️spatial-media.rs`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🧪️tests/🛰️mounted-runtime/🎞️spatial-media.rs`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🧪️tests/🛰️mounted-runtime/📂️folder.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/✋️gesture-laws/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/✏️editor/🧪️tests/🔬️media-in/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️shell-commands/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/📝️registered-edit/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/🧰️harness/🦀️.rs`

These test harnesses still destructure shell `SendMessage` without the new field. Match `origin: None` where they consume unscoped shell frames; do not ignore scoped origins in production routes. The plugin tree contains no `BackboneTransport` implementations.
