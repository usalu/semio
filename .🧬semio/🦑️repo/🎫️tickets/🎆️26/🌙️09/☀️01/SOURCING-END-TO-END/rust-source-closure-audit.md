# Rust source closure audit

The frozen snapshot /Users/ueli/.l/3f08/c/aeadff32f6b8 contains 5,892 Cargo manifests. A direct readRustSourceClosureV1 scan admitted 5,761 targets with macOS aarch64 cfg and all declared features enabled conservatively. It found three unresolved modules, all unconditional: Store backbone replay_large_source (the known failure), Store engine replay_probe, and energy mutations native compound. Other failures concerned generated inputs without the compiler observer and do not establish missing modules.

Store engine source missing in snapshot and live checkout: 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/📥️lifted/🏪️store/🔏️replay-probe/🦀️.rs. Cargo.lock overapproximation reaches it by semio-plugin-describe → semio-os-kernel → semio-os-store-engine.

Energy source missing in snapshot and live checkout: ✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️native/🧬️value/🌐️plane/🪟️compound/🦀️.rs. Its package is outside the descriptor emitter lock graph.

With each absent leaf supplied as empty bytes only in memory, the same reader completed both containing target closures under macOS cfg without another missing sibling. Children inside the absent files cannot be checked.

No replay-probe or ParentReplayProbe content was found in .cache/f/lost. Earlier research in .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/parent-replay-probe-input.md records the same missing module and a missing test fixture.
