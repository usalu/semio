# TypeScript archive copy

App-channel tag 52 has a distinct CopyDocumentArchive command, with matching codec and shared golden vector. The copy host reuses the poll, cancellation and acknowledgement lifecycle and clears the old root cache after success. AppChannelClient and React PluginRuntime expose dedicated copy methods; single-command ingress recognizes copy as a non-adopting archive operation. The explicit portable archive picker requires that copy method, with no restore fallback. Existing reload, reopen and merge paths continue to use load or merge.

Verification: copy host and wire contract tests 4/4 passed (run 20261227T001717097Z-51213-dv4l39). Full natural-scope fixture 49/49 passed after updating its effect-owner mock, portable page/cancellation fixture and current retry behavior (run 20261227T001225645Z-7615-57pcms). Targeted typecheck timed out at the repo MCP boundary after 300 seconds; full Rust/TS integration and candidate browser verification remain pending. The archive browser regression now requires distinct saved document IDs, reopening both and restoring the copy after reload; the old baseline still fails at its known recovery error (run 20261227T001634032Z-47575-k2c3pw), so post-copy checks require a successful candidate.

Channel version 28 TS/JSON mirror and fixture edits:

- 🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🔀️exchange/🧪️tests/🔣️.json
- 🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🧪️tests/demand.test.ts
- 🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🧪️tests/receiver.test.ts
- 🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/📦️catalog-package/🔣️.json
- 🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/📥️signed-original-media/🧪️tests/🟦️.test.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🧫️fixtures/🔐️hub-live-catalog/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/💡️inference/🧪️tests/🧫️fixtures/🧩️neutral-descriptors/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧩️actor-wire-helpers/🧪️tests/🔣️secondary.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🧪️tests/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🧪️tests/witness-route.test.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/✅️ack-control/🧪️tests/🟦️.test.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/🛑️control/🧪️tests/🟦️.test.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/🛑️scheduler/🧪️tests/🟦️.test.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/🛑️transport/🧪️tests/🟦️.test.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/🧪️tests/🟦️.test.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️commit-witness/🧺️escrow/🧪️tests/🟦️.test.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/🧪️tests/custody.test.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️window-selection/🧪️tests/🟦️.test.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🪪️execution-lease/🧪️tests/commit-witness-capability.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧪️tests/🧫️fixtures/🔏️document-execution-target-lease-v1/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/🧊️wgpu/⌨️native-entrypoint/🚪️headless/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/🪟️browser-actor-messages/🧾️witness/🟦️.test.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧪️tests/operation-completion.test.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧪️tests/🧫️fixtures/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🧾️describe/🧪️tests/🧫️fixtures/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🧪️tests/🧫️fixtures/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/🧪️tests/🧫️fixtures/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧪️tests/🧫️fixtures/🧬️catalog-publication/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧪️tests/🧫️fixtures/🧊️fresh-staging/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🛂️describe/🧪️tests/🧫️fixtures/🧫️descriptor-freshness/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/🪪️bindings/🏛️catalog/🧪️tests/🧫️fixtures/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧫️fixtures/🚀️local-hub.json
- 🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory/🌐️browser-document-open-v1.json
- 🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory/🧭️document-open-plan-v1.json
- 🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts
- 🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts
- 🧰️framework/🔨️modules/📇️directory/🧬️schema/📂️document-open/🟦️.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/🧬️schema/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🎬️media-export-wire/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🎬️media-export-wire/🧬️schema/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🪪️document-identity-wire/🔣️.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/🏗️startup/🧪️tests/🧫️fixtures/prepared.json
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/🏗️startup/🧪️tests/🧫️fixtures/🔣️.json
