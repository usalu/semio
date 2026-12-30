# Descriptor emitter staleness

At 03:36 UTC the active retry's official check reported eight changed source files, first Cargo.lock. Its output does not enumerate all eight; the later independent observations below cannot identify that historical set.

The retained prototype/Darwin product's `compilation/receipt.json` has 3,173 indexed input claims. At 03:36 UTC, independently hashing 2,237 claims whose recorded absolute paths were directly inside the current original workspace and outside .cache found six differing file claims and no missing among that subset:

- 🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/📦️stock/🎟️scope/🦀️.rs
- 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json
- 🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/🦀️.rs

936 other input rows were outside that direct subset or not eligible file/hash claims and were not evaluated. Invocation inputs are separately indexed; this observation did not evaluate them. The authored freshness implementation maps snapshot and live paths to the selected source root, compares recorded source hashes, and separately evaluates Cargo manifests, configuration and lock; changed root manifest and lock may still pass selected-project/lock-closure projection against retained bytes. Therefore raw hashes do not reproduce the official stale verdict or reveal its exact eight. Reads were sequential during active work and do not prove an atomic cut. No emitter, planner, compiler or custody lease was invoked.

## 05:21 UTC observation

At 2026-12-30 05:21:25 UTC, the retained product manifest SHA-256 matched `d3726c850c878c5b69c4366ba33b50984f5ba6cbb7fc7805f3470e08663280f5`; compilation receipt SHA-256 was `b98e212206bc2e9a27fcfb0a20f490b0dd2fb32cccc52788df2f8079ca6214be`. The same direct workspace subset contained 2,237 claims, with one changed and none missing: `🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs`. The remaining 936 input rows and invocation inputs were not evaluated. This sequential raw comparison does not apply the official selected-root mapping or Cargo lock and manifest projections and does not establish the retry's official freshness verdict.
