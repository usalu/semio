# Native Sourcing and Workflow Checks

The repository routed the runner library and the Puzzle receiver fixtures below without compiling them. The runner binary is separate and must also type-check because it owns committed-generation wiring. The native Pack helper test is included from its Rust owner, and the complete Run storage Native/TypeScript owners are separate. The actual Bun Run SQLite suite passed 58 tests and 346 assertions. Current status only reflects routing and fixture verification.

```text
🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/🧪️tests/🔬️unit/🦀️.rs: cargo cargo-test, typecheck none, budget 8100 s, runs `repo cargo --store=shared --configuration=prototype -- test -p semio-os-run --lib`
🧰️framework/🔨️modules/🎒️pack/🔌️io/🧪️tests/🔬️native-unit/🦀️.rs: cargo cargo-test, typecheck none, budget 8100 s, runs `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-pack-io --lib`
✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️panels/🧾️history-kit-close-laws/🦀️.rs: cargo cargo-test, typecheck none, budget 8100 s, runs `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-puzzle-3d-editor --test editor-panels`
```

The actual two-plugin route requires trusted Sourcing and Puzzle Wasm components in the matching catalog/profile, plus a complete Studio workflow and curated source archive. See [Headless Catalog Journey](catalog-headless-journey.md).
