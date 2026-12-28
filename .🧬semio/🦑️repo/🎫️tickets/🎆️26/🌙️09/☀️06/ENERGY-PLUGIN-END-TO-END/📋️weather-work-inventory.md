# Weather work inventory

The standalone uncompiled Rust archive owner and its tests are in `archive-owner-experiment.rs` in this ticket. Its former production file was moved and its actor module mount removed. It is not connected to a worker or claimed as durable persistence.

The source work retained from this task is grouped below; the paths are relative to the repository root.

- `🌎️hub/🧩️compositions/🔋️energy/🧩️component/📦️packages/🦀️rust/Cargo.toml` and `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔢️binary/` component metadata and plugin descriptor: deferred EPW topic and ownership.
- `✏️s/🧑‍💻dev/🎭️variants/🔋️energy/🧪️tests/🌦️weather-route/`: closure and activation fixture.
- `🧰️framework/🔨️modules/🛂️manifest/🏷️plugin-tags/` and `🛂️manifest/🧪️tests/🏷️plugin-tags/`: missing tag implementation and fixture-backed tests.
- `🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/🛑️close-receipt/`, its worker message union and worker wire: close-preparation schema and TypeScript wire codec.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧵️backbone-worker-wire-and-history-envelopes/🦀️.rs`: Rust close wire value and unrun test.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🛑️close-preparation/`, worker entry and folder-hub durability tests: TypeScript exact-owner preparation, admission barrier and settlement tests. Rust and shell close integration remain incomplete.
- Renderer `🏛️ShellHost/📥️open-and-bind/`, `📤️document-transfer-tabs/🔶️scope/`, `🔗️linked-artifact-source/`, `🔌️PluginRuntime/🛰️runtime-singletons/linked-read-effect.ts` and linked-read tests: captured binding owner, persisted-only verification, completion retirement and tests.
- Renderer `🎯️targets/🧊️wgpu/🐚️plugin-bridge/` and `🎞️frame-worker/🔗️linked-artifacts/`, associated worker lifecycle/host I/O and focused tests: browser linked source, actor request ownership and bounded snapshot bridge. Wgpu natural-file binding is not complete.
- Renderer wgpu host receipt test and `🌉️ProgramBridge/🧪️tests/📦️frame/🧫️attributed-document-effects.json`: stale archive-size boundary fixture corrected.
- Renderer shell local-folder explicit-instance archive writer and focused shell test; `🎮️focus-and-input/⌨️registers-and-context-menu/` directory-retirement ownership fix and test.
- Ticket `acceptance/scenarios/05-imported-weather.ts`, probe and `📓️linked-weather-route-audit.md`: staged chooser and deferred-load acceptance, observations and limits.

The shared worktree's read-only Git status reports thousands of staged deletions and untracked paths, including files still present in the replica. It is not a reliable per-agent change inventory; the list above identifies work by task history rather than attributing the entire status output. No Git mutation was performed.
