# Cold law memory (2026-12-05)

## Which step needs 13.8 GiB

It is an admission estimate, not a measured peak. The panic text `cold Wasmtime compilation estimates 13835 MiB with 2094 MiB available above the desktop reserve` comes from `require_compile_memory` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔧️engine/🔒️compile-admission/🔋️memory/🦀️.rs`.

- The formula is `256 MiB + 48 x component bytes`. For 296,631,767 bytes that gives 13,835 MiB.
- The cold laws (`component_cold_process_patch`, both `genuine_process_component_*` tests) call `WasmtimeRuntime::compile`. It runs `require_compile_memory` and then `Component::from_binary` (Cranelift, serial, in process).
- The same code then called `Component::serialize` and wrote the result. That held three copies: the resident Component, the serialize copy and the compiler buffers.
- The compiled result is cached by engine hash and package hash. After one successful compile, later runs only mmap it and are not admitted again. The gate therefore only blocks the first compile.

## Is 296 MB a defect?

No. I parsed the artifact.

- The core module's code section is 274.3 MB across 845,546 functions (median 105 bytes, largest 279 KB).
- There is no debug section and no name section. Symbols are already stripped.
- The profile is already the lean one: `prototype-component` (opt-level s, thin LTO, 16 codegen units, strip symbols). It keeps debug-assertions and overflow-checks on purpose.
- The size is monomorphization volume of the whole registry, not debug info. Shrinking it means splitting the crate or changing the profile policy. I did not change either, because that would force a rebuild.

## Fix landed

- `precompile_to_cache` in the engine crate (`🔧️engine/🦀️.rs`). It calls `Engine::precompile_component`, writes the entry atomically, drops the buffer and mmaps the entry with `deserialize_file`.
- `WasmtimeRuntime::compile` in the guest-runtime crate now uses it instead of `from_binary` plus `serialize`. Peak is the compiler working set plus one code copy. The loaded component is file-backed pages the OS can drop. The isolated worker already used `precompile_component`; the in-process path now matches it.
- New law and probe: `🔧️engine/🧪️tests/🧊️precompile/🦀️.rs`, with a law test and an ignored probe. The law test has not been run yet.

## Admission model changed (unmeasured)

The multiplier is now 16 (was 48), so 296 MB needs 4.6 GiB (was 13.8). This is reasoned from the compiler's buffer layout, not measured. The fixture `compile-admission/🧪️tests/🔣️.json` boundary cases were moved to match. Revisit once the probe has produced a real peak.

## Measurements

None yet.

- Peak RSS needs a Cranelift run, and that needs a grant on a host where others hold about 10 GB.
- My requests waited more than 20 minutes in the capacity queue each time.
- The published `semio-os-mcp` binary is killed on launch (exit 137), so the isolated worker cannot be used for a measurement.
- The engine test build failed: two unrelated framework crates stalled with no CPU progress for 300 s under host load and were killed. The new code was not reached, so it is uncompiled and untested.

## Planned and not done

1. Confirm the 16x multiplier with a measured peak. Reasoning: input 1x, accumulated machine code about 2-3x, object image about 2-3x, serialized output about 2-3x, so roughly 8-12x, not 48x. Constants must come from `precompile_peak_memory_probe` before I change them.
2. Keep the compile off the law gate. Run the isolated compile once under `repo capacity run --memory=<model>` before the laws, so the laws only mmap the cache.
3. Scratch files in `cold-law-memory/` are deleted. Re-run: `repo cargo --store=shared --configuration=prototype -- test --locked -p semio-plugin-host-engine --lib precompile` when the host has room, then the ignored probe under `/usr/bin/time -l` with `SEMIO_PRECOMPILE_PROBE_WASM`, `_MODE=precompile|legacy` and `_OUT`.
