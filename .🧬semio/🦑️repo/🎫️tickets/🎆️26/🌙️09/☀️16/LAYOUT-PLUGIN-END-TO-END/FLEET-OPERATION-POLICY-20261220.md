# Fleet operation catalogue policy

After the scoped dependency bootstrap, the fleet frame-planning request reached the launcher. It stopped before remote submission because the command catalogue read `unboundNativeOperations`, a key the current policy no longer declares. The schema declares `dedicatedCommandTokens` for operations that require their own transport. Both catalogue construction and operation resolution now use that same schema field. The checked-in `test-rust` dedicated token remains excluded from the generic route.

The independent Python catalogue oracle had the same obsolete key. After aligning that reader, it separately rejected the authored policy because its fallback record omitted the required environment control. I restored the exact previously authored `SEMIO_FLEET_RUN_FALLBACK=off` values from the sealed source contract. This preserves a caller's ability to refuse local execution, the explicitly allowed fallback fault, and the rule that a named worker never falls back locally.

Bun verified the live catalogue's valid policy, the explicit fallback setting, and four neutral allowed and refused request cases. Python independently matched the policy and the same four decisions. Runs `20261220T120603948Z-93052-de8f0m` and `20261220T120603918Z-93053-jis9kv` passed. The remote native frame-planning test remains unverified.
