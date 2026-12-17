# Model-only component target

The inferred `component-model` target selects the existing model facet and has its own target-named store receipt. The original `component` target retains its browser command, dependencies, and receipt. The new target depends on the real descriptor emitter and native sources, without browser tooling. Prototype model description uses the existing local description mode; it does not rewrite a committed descriptor.

The schema is `📸️snapshot/🎯️source/🧬️generated/🔣️.json`; its exports and source recognizer, `🕸️graph/📥️inference/🧩️component-targets/🟨️.mjs`, and the TypeScript and Rust `driver-stages/📋️contract` argument parsers carry the new target and facet. The driver invokes the selected facet. The ordinary task backend detects target-named declared receipts and settles them through the existing store-receipt owner; a live model publication has not been exercised.

Neutral JSON cases cover independent browser and model receipt selection, supported and invalid facet arguments, and model inference. The existing TOML parser and Node argument parser act as independent oracles. Focused checks passed: inference 1 test / 50 assertions, recognizer 1 / 18, driver parser 1 / 25, existing stage ordering 2 / 5. Rust parser syntax was checked with the pinned compiler; compiled Rust and an actual component build remain unverified. No heavy build was run.
