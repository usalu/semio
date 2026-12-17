# Cargo Token Physical Cores

The host correctly reports ten logical CPUs. The 40 in the native Cargo progress line came from the admission policy's deliberately overcommittable demand ceiling: `load.perCoreCeiling = 4` multiplied by ten host cores. Native Cargo's token grower also compared its sampled busy logical cores against that demand ceiling, even though the busy measurement cannot normally exceed ten. As a result a two-token run at 6.3 busy cores could grow immediately to its ten-token preference; actual CPU saturation could not by itself reverse that growth. This finding is a source-level explanation of the reported line, not a measured attribution of the macOS memory incident.

The native `Launch::attach` path now gives `cargo_token_target` the logical `cpu_count()` directly. At ten cores, 6.3 busy, two current tokens and ten preferred, the existing one-spare rule yields four tokens; nine busy yields two. The admission queue retains its four-times demand allowance. The per-unit memory broker is unchanged, as are the preference and booked lower bounds. A running installed binary must be rebuilt before this source change affects it.

The TypeScript Cargo fallback uses its separate `openCargoJobPoolV1` growth controller. Its target comes from `readCompileUnitsHostV1` and `planCompileUnitsV1`, with `availableParallelism()` as the host core count, a 50% per-compile share, memory constraints and pressure reductions. It does not call the native sampled-busy token function or multiply by the admission ceiling; it also does not subtract sampled busy CPU. A nested Cargo already handed a live jobserver inherits it instead of creating another.

Managed Bun validation passed 12 tests, including the language-agnostic ten-core vectors, an independent SQLite calculation, and a source-wiring check. The same fixture is registered for the Rust evaluator test and the native launch has its own focused unit test. Neither native compile/test was run during host pressure. Exact selectors, when capacity permits:

- `repo cargo test -p semio-framework-repo-cli --lib cargo_tokens_use_physical_cores_instead_of_the_queue_demand_ceiling`
- `repo cargo test -p semio-framework-capacity-decision --test job-tokens`
