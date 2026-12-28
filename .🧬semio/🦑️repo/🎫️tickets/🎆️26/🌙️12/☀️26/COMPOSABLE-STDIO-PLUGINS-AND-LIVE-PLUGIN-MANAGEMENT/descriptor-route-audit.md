# Descriptor route audit

The native `repo components describe` front always plans `repo run workspace:components --output=stream -- describe ...` and optionally provisions dependencies first. The model facet is default; selecting explicit plugin IDs and `--profile prototype` narrows the build, but no graph-bypass flag is exposed.

The TypeScript driver requires an issued invocation and compiler control. `describeComponentsV1` calls the repository component driver with `describeMode: "write"`; it builds selected components and emits and publishes semantic descriptor pairs from fresh bytes. `repo cargo build` supports named Wasm packages through the repository gate but by itself does not perform descriptor emission or publication. No supported graph-free command that performs both steps was found.

Sources: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🦀️.rs`, adjacent `🟦️.ts`, and `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`.

`repo generate plugin-glue --help` unexpectedly executes its generator. All plugins reported missing glue and the source continues before writing; no inventory path was written. Its unconditional final count misleadingly says inventories were written. A successful write would target `✏️s/🔌️plugins/<plugin>/📦️packages/🦀️rust/🤖️generated-subset-inventory.txt`.
