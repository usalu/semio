# Build memory of the official Puzzle browser build (14 December)

Source: `bindgen-memory-dec13.md`, `aact14-activation-runbook.md` blocker B2. The official wasm build itself was NOT started.

## Changes

1. wasm-bindgen post-link admission (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission`)
   - `🛠️post-link/🧬️schema/🔣️.json`: wasm-bindgen `megabytesPerInputMegabyte` 24 to 38. Cold grant of the 167 MiB core (174 996 228 bytes): 6854 MB (measured peak above 6239 MB). Larger inputs scale at 38 MB per MiB.
   - `🏔️ceiling/🧬️schema/🔣️.json`: 16g class `postLinkMegabytes` 2048 to 7000 (the repo clamp). `Math.min(budget, ...)` in `🛠️post-link/🟦️.ts` needed no change, it reads the class. It is the only worker class.
   - `🏔️ceiling/🟦️.ts`: class demand law. A post-link tool runs alone after the link of its package, so it takes the place of the final link and the library unit: demand = reserve + graph plan + max(final + library, postLink) = 6144 + 2048 + 7000 = 15192 of 16384 MB (fits). The old rule `postLink < final` is now `postLink <= holdable` (10240 MB).
   - wasm-opt and wasm-tools keep their factors; their cold cap is now 7000 MB too (wasm-opt 32 per MiB reaches it at 195 MiB).
2. `@semio-tech/framework-rs:generate` reservation: it is not declared per target. The cold reservation comes from the kind of the target (`generate`, classified by name) in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json` (`hostCapacity.kinds.generate.megabytes` 1024, grant 1075 with headroom). Set to 2400 (measured 2276 MB). A class that learned a peak replaces it. Side effect: every cold `generate` target now reserves 2400 MB until its class has learned a smaller peak.
3. Names: the official wasm path (`.cargo/config.toml`, `[target.wasm32-unknown-unknown]`) used the default legacy symbol mangling. The ticket's own build (`brw-check-browser-core.py:87`) passed `-Csymbol-mangling-version=hashed -Zunstable-options`; that is the whole difference (same code size 132 to 133 MB, names 19.7 MB against 194 MB). The policy code (`🕸️wasm-build/🟦️.ts`, `🕸️wasm/🔣️policy/🟦️.ts`) sets no profile flags, no debuginfo difference was found there. Fix at the level of the config: the wasm32-unknown-unknown rustflags now carry `-Z unstable-options -C symbol-mangling-version=hashed`. Cost: every cached wasm32-unknown-unknown unit changes its key, so the next official core build is a full compile (about 148 min). Gain: names about 10 times smaller, less bindgen memory, package about 140 MB smaller.
4. `cargo-growth` counted as foreign load: not changed. `foreignMegabytes` is `nonCompiler()` (the largest non-rustc process, `🟦️.ts:726`), and the growth rows only print it; whether the grant itself blocks its own unit is not proven by the code read, and a change without a reproduction would be a guess.

## Tests

- `🛠️post-link/🧪️tests/🔣️.json` (language-agnostic corpus, budget 7000), Python oracle `🐍️.py` factor 38; new cases: 167 MiB core gives 7 186 939 904 bytes (6854 MB), wasm-opt 300 MiB is capped at 7000 MB.
- `🛠️post-link/🧪️tests/🟦️.ts`: new test "cold grant of the 167 MiB core between 6300 and 7000 MB", budget 7000, demand `6144+2048+7000`, broker case 892 MB cold.
- `👷️worker-class/🧪️tests/🟦️.ts`: demand `6144+2048+7000`.
- `🕸️wasm/🔣️policy/🧪️tests/hashed-names.json` and `hashed-names.test.ts`: the browser target flags hold hashed mangling, read by the repo TOML parser and by Python `tomllib`.

## Results (`repo test-file`, run 20261214T042615376Z-101698-q47c31)

- post-link tests: 7 pass. ceiling history: 8 pass. hashed-names: 1 pass.
- worker-class tests: 5 pass, 1 fail: "the reserve of the class equals the floor plus the interactive reserve" expects 6144, reads 7372. Not caused by this work: the `hostCapacity` floor (`floorBasisPoints` 2000, line 233 of `🏗️build/🔣️policy.json`) gives 3277 MB plus 4096 MB; the policy file carries another concurrent edit (`unobserved`) that is not mine. The demand test of the same file passes.

## Follow-up: class data corrected (coordinator)

- 16g `osReserveMegabytes` 6144 to 7372 (the live policy gives floor 3276 + interactive reserve 4096; the worker-class test reads 7372, not 7373). Holdable is 16384 - 7372 = 9012.
- `postLinkMegabytes` 7000 to 6900 (largest fit: 16384 - 7372 - 2048 = 6964). Demand = 7372 + 2048 + max(5632, 6900) = 16320 of 16384 MB. The 167 MiB core still gets 6854 MB.
- Updated: ceiling schema (values and reasoning), post-link corpus (budget 6900, wasm-opt cap case 7 235 174 400 bytes), post-link tests, `🧢️unit-ceiling` test (osReserve), worker-class tests (osReserve 7372, holdable 9012, demand).
- `repo test-file`: post-link 7 pass, worker-class 6 pass, hashed-names pass, ceiling history 8 pass. `🧢️unit-ceiling`: 13 pass, 2 fail, both unrelated: error text now "invalid native-build.admission.unknown-worker-class" (test expects "Unknown worker class"), and the stdio-binary-editor wasm32-unknown-unknown peak 2364 MB above 1536 MB, not on the carving list.

## Follow-up 2: `🧢️unit-ceiling` fixed

- (a) Unknown worker class: the module raises the typed refusal `native-build.admission.unknown-worker-class` for some calls (the beyond-host test already asserts the code) and the en text "Unknown worker class {workerClass}" (table `📖️texts/🔣️.json`) for others. The two asserts now accept the code or the en text by regex.
- (b) The ledger (shipped plus this machine's) lists 10 wasm32-unknown-unknown library units above 1536 MB that were not carved: stdio_binary_editor 2364, plugin_actor_input_wire 2164, os_flow_host_core 2141, plugin_actor_input_decoder 2132, os_flow_host_session 1938, puzzle 5d/3d/2d diff 1817/1772/1753, os_flow_wasm 1686, framework_kernel 1580. Each is declared in the ceiling schema carving list with its measured peak, a budget at 6 percent above (within the 10 percent law), an action (`split-app-fleet` for the binary editor like its sibling entries, `split-families` for the rest) and a ledger source note. A crate split was not chosen: the units are the Puzzle browser closure, and the policy says a listed unit waits for its split.
- Resolved entries (peaks now within 1536 MB, e.g. pdf_model_object) are only reported by the test, not removed here.
- `repo test-file`: unit-ceiling, post-link, ceiling history, beyond-host, worker-class all pass (5 of 5 files).

## Follow-up 3: one refusal for an unknown worker class

The one remaining path that threw a plain `Error("Unknown worker class ...")` (`🎟️admission/🟦️.ts:229`) now raises `refuseNativeBuildV1("invalid","admission.unknown-worker-class",...)` like the four in `🏔️ceiling/🟦️.ts`; the en/de texts stay in `📖️texts/🔣️.json`. Both asserts of `🧢️unit-ceiling` now check exactly `"unknown-worker-class"`. `repo test-file`: unit-ceiling, beyond-host, post-link, ceiling history all pass.
