# 🌉️ Gateway family test programs from live-next

## Laws that build the wasm test component (no rows for a 16 GB worker)

The builder is `semio_framework_test_fixture_reader::wasm_component_in` (`🧰️framework/🔨️modules/🧪️test/🧲️fixture-reader/🦀️.rs`, macro `wasm_component!`). It runs `cargo build --target wasm32-wasip2` inside the test.

| Package | File | Laws |
|---|---|---|
| `semio-plugin-interpreter-runtime` | `🧠️interpreter/🏃️runtime/🧪️tests/🔬️owned-instance-open/🦀️.rs` | `a_trapped_owned_instance_refuses_every_later_turn`, `descriptor_codec_probe_reuses_private_assembled_actor`, `codec_calls_answer_from_the_assembled_origin_exactly_what_a_fresh_instance_answers`, `a_call_waiting_for_another_calls_assembly_relays_its_fuel_honours_its_cancellation_and_takes_over` |

Outside the gateway family, the same helper: `🔌️plugin/🖥️host/🧪️tests/🔬️owned-instance-open/🦀️.rs` (guest laws): 10 of 11 tests, one of them an ignored speed probe.
No law named `guest_print_law` or `a_passed_deadline_ends` was found in the sources of live-next, the live tree or `gatewaytest-src`. The `.wasm` mentions in `🌉️mcp` (plugin paths, folder reopen, cold image, registry) do not call the builder; whether any of them needs a staged component shows in its run.

## Run these laws with a component built once (written into live-next)

`wasm_component_in` reads `SEMIO_PREBUILT_COMPONENTS`. When it is set, the helper returns `<that directory>/<cargo file name of the component>.wasm` (for the fixture `semio_plugin_host_test_component.wasm`) and builds nothing; a missing file is a panic that names it. A row on a large worker builds the component once; how that file then reaches a 16 GB worker (in the copied tree or otherwise) is for the fleet session to say. The crate is a dev dependency of many test programs, so they rebuild once.

The fifth `owned_instance_open` law (codec-image), `guest_print_law` (gateway-src) and `a_passed_deadline_ends` (codec-src) are not in live-next; candidates after this plugin build.

No finished `semio_plugin_host_test_component.wasm` exists any more (searched `.cache/native-mcp`, `.cache/b`, `.cache/f`; the image was pruned). The four laws wait until the fleet links one.

## Compile of the test programs

`gateway-check-fleet` 16:41 on `g1-m02`: `check --tests --keep-going` of the seven packages from live-next (copy of 16:34), exit 0, no compile error. Nothing to correct.

## Results

| Package | Filter | Result | Cause (ours / others' newer / red in the frozen line) |
|---|---|---|---|

`SEMIO_PREBUILT_COMPONENTS`: the Rust law passed on 25 December 05:03 (`prebuilt-components-fleet`, 1 of 1, `g1-m16`, built from the view tree).
