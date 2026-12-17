# C121 Retained Input Preflight

The c121 and ddb snapshot inventories each have 323 link records: 315 under `node_modules` and eight generated `dist`/`📤️dist` links strictly below the original workspace Products root. No other recorded links were found. This is inventory evidence, not proof of a later materialized overlay.

The two cuts have identical SHA-256 bytes for the retained Preview2 policy and its four selected inputs: root `bun.lock`, root `package.json`, Preview2 patch and WASI source. Root Cargo.toml/Cargo.lock, Hub Cargo.lock and Hub package manifest also match. This does not fetch or verify the pinned archive, run the issued source preflight, or cover every selected Cargo recipe.

Each snapshot's longest recorded relative path is 210 UTF-16 code units. An actual overlay prefix including its separator must therefore be at most 46 units for every recorded path to fit a 256-unit bound. This does not measure generated outputs or platform byte limits. Prior ddb copy/proof reached later stages; that does not prove all c121 downstream paths. No owner, build, archive fetch or source mutation occurred.
