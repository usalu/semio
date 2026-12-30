# `fn_addr_eq` in the tree

Judged 2026-12-22 against today's files (before patch 8 is applied).

## Verdicts

- **Identity of a registration** (a codec, a route, a serializer): wrong. These are the files patch 8 covers (`../lost-95907161/patches/`).
- **Everything else compares a clock** `fn() -> Option<u64>`: the check asks whether a caller hands back the admitted clock. A copied pointer value always compares equal, so the comparison itself is sound. It can only refuse wrongly (never accept wrongly, except when two identical clocks are merged, which behaves the same) when the two sides are built in two places and the function may be inlined. A false refusal is a failure, not a slowdown, so none of these is a "harmless shortcut".
- The repair is therefore at the clock, not at the comparison: `#[inline(never)]`, which `default_now_us`, `default_now_ms`, `logical_now_us`, `default_clock_us`, `try_now_us` and `browser_now_us` already carry.

## Production clocks without it

| Clock | Built at | Verdict | |
|---|---|---|---|
| `original_job_clock` (plugin reactor, wasm p2) | 9 sites, admission and later calls | wrong | patch 9 |
| `original_frame_now_us` (renderer browser worker, wasm32) | admit, step and succession | wrong | patch 9 |
| `actor_execution_clock` (plugin reactor, wasm p2) | one site, many calls | at risk only | patch 9 (same file) |
| `process_clock_us` (job stride) | one site | harmless | |
| `world_pump_clock`, `actor_identity_clock`, `close_clock` | one site, a fresh pump per call | harmless | |
| `precompute_work_clock`, `raster_frozen_now_us` | behind test features, or never passed as a value | test or unused | |

Test clocks (293 clock-like functions in test code, none never inlined) are built in debug test binaries; they are not judged one by one.

## Patch 9 (`9-clock-identity.patch`), not compiled

Crates: the plugin reactor and the wgpu renderer. Both clocks exist only on WebAssembly, so a native test cannot build them twice. Each crate therefore gets a law that reads the source and requires the attribute. This is weaker than the requested "build the same function twice": that property only shows in an optimized WebAssembly build.

The search for clock functions is by name (`now`, `clock`, `time`, `micros`, `_us`, `tick`): a clock with another name would be missed.

## All comparisons

| File | Lines | Verdict |
|---|---|---|
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/⚙️compute/🎟️original/🦀️.rs` | 29 | clock custody — correct while every production clock is never inlined |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🚀️original-field/🦀️.rs` | 26, 322 | clock custody — correct while every production clock is never inlined |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🚂️engine/🦀️.rs` | 94 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🔨️modules/⏱️trace/⏱️clock/🧪️tests/🔬️standalone/🦀️.rs` | 21 | test |
| `🧰️framework/🔨️modules/⏱️trace/🕰️clock/🦀️.rs` | 19 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/🦀️.rs` | 69, 88, 106 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🎟️source/♻️close/🪢️loan/🧪️tests/🦀️.rs` | 7 | test |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🎟️source/🦀️.rs` | 65, 181 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🎟️source/🧪️tests/🦀️.rs` | 21, 23 | test |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/📸️capture/🦀️.rs` | 15, 29 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs` | 107 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️testing/🎟️caller/🧪️tests/🦀️.rs` | 18, 46 | test |
| `🧰️framework/🔨️modules/🧵️job/👷️worker/🎟️authority/🚪️admission/🦀️.rs` | 20 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🔨️modules/🧵️job/👷️worker/🎟️authority/🦀️.rs` | 202, 272 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🔨️modules/🧵️job/📬️outcome/⏸️continuation/🎟️origin/🦀️.rs` | 70 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🔨️modules/🧵️job/📬️outcome/⏸️continuation/🎟️source/🎟️origin/🦀️.rs` | 8 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🔨️modules/🧵️job/📬️outcome/⏸️continuation/🎟️source/📒️book/🦀️.rs` | 20, 56 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🔨️modules/🧵️job/📬️outcome/⏸️continuation/🎟️source/🦀️.rs` | 12, 91 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🔨️modules/🧵️job/📬️outcome/⏸️continuation/📦️capsule/🦀️.rs` | 31 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📥️lifted/🚪️io/🦀️.rs` | 146, 249, 250 | registration identity — patch 8 replaces it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🦀️.rs` | 117, 339 | registration identity — patch 8 replaces it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/🦀️.rs` | 216 | registration identity — patch 8 replaces it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🧮️cursor/🦀️.rs` | 20 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎟️native-caller/🧪️tests/🦀️.rs` | 19, 42, 44 | test |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎬️media-slots/📤️slot/🦀️.rs` | 25 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎬️media-slots/📥️props/🦀️.rs` | 32 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🦀️.rs` | 28 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs` | 83 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/📥️receiving/🎟️source/🦀️.rs` | 12 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🏠️native/🗂️origin-registry.rs` | 17 | registration identity — patch 8 replaces it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/🎟️call/🦀️.rs` | 91 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/🎟️call/🧮️unit/🦀️.rs` | 34 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/🏗️startup/🦀️.rs` | 18, 28 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧵️instance-root/🦀️.rs` | 45 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📤️serialization/📦️owned/🦀️.rs` | 90 | registration identity — patch 8 replaces it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/🧭️io-mechanism/🦀️.rs` | 140, 144 | registration identity — patch 8 replaces it |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🧮️compute/🎟️invocation/📋️parameters/🦀️.rs` | 15 | clock custody — correct while every production clock is never inlined |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/🧮️compute/🎟️invocation/📋️parameters/🧪️tests/🦀️.rs` | 6 | test |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/⏱️evaluation/🦀️.rs` | 364 | clock custody — correct while every production clock is never inlined |
