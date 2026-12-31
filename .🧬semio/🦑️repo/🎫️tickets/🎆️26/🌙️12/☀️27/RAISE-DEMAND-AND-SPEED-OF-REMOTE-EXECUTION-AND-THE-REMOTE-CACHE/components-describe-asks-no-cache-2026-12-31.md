# 🧊️ `components describe` on g1-m16: 620 units without the unit cache (31 December 2026)

**Corrected 02:38:** the "silent way out" below was not taken on g1-m16: without the wrapper nothing would have been counted. More likely the fleet part was off. See `m16-without-cache-and-m08-lost-uploads-2026-12-31.md`.

Reading only, on the hub's sources. No run, no question to a machine. Nothing here was seen on g1-m16.

Paths: `N/` = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/`, `L/` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`, `P/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`.

## Verdict

**The path does set the cache.** I found no place where `components describe` drops it by design or with the source copy. One silent way out exists. Whether g1-m16 took it is **not known**.

## 1. The chain, as read

1. `P/🏗️build/🧩️driver-stages/🟦️.ts:525` `describeComponentsV1` → `:314` `withRepositoryCompilerStoreV1` → `:377` `runNativeBuildDriverV1({… environment: store.environment …})`.
2. `L/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts:100` puts `SEMIO_UNIT_CACHE_ROOT` and `unitCacheWrapperEnvironmentV1(…)` into `store.environment`.
3. `N/🧩️component-pass/🟦️.ts:1235` starts each pass with `RUSTC_WRAPPER: scheduler, ...compilerWrapperEnvironmentV1(scheduler, …, options.environment, …)`.
4. `N/🎟️admission/🟦️.ts:1362-1365` answers the cache chain when root and wrapper are both there and `SEMIO_UNIT_CACHE` is not `off`, else `{}`: Cargo then keeps the scheduler alone, with no event, no lookup, no counter.

`artifactCompilerEnvironmentV1` (`N/🎟️admission/🏗️artifact/🟦️.ts:44-45`, the trail) serves the `artifact` pass of planned builds and web wasm (`N/🟦️.ts:1620`, `N/../🕸️wasm-build/🟦️.ts:235`), not the component pass.

**The silent way out** (`L/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts:56-68`): when the wrapper cannot be sealed (`ensureUnitCacheShimV1` throws), one refusal line goes to stderr, no wrapper is set, and the build goes on. It stops only when the **build mode** is `release` (`requireReleaseUnitCacheV1`). `--profile release` of `components describe` is the Cargo profile; the build mode comes from the caller (`authority.original.buildMode`, `🟦️.ts:527`). So a release-profile describe in another build mode can compile everything uncached. Forgotten rather than meant: the docstring above it says a release never runs silently without the cache.

Other explanation, not excluded: the wrapper ran and counted elsewhere. Events and counters go to the cache of the compiler image of that build mode and to the workspace the chain names (`L/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🌐️environment/🟦️.ts:29`); a source copy as workspace would also lose the fleet facts (`:42`).

**What decides it** (one look at that machine's build log): a `unit-cache attempt <id>` line per pass is printed either way; a refusal line of the wrapper (`unitCacheWrapperRefusalV1`) means the way out; without it, look for `<id>` in `x/g.jsonl` of the image.

## 2. Which commands

Every run of the component driver shares points 1 to 4: build, describe, both facets, wasm targets (read: one `runNativeBuildDriverV1`, two call sites `:314` and `:377`). So the way out, if taken, is not special to `describe`.

## 3. `unitCache:false` for web wasm

`L/🏃️process/🕸️wasm/🔣️policy/🟦️.ts:162`: **no reason is given there.** The only stated meaning is the type's (`…/🏗️compiler/🛤️lane/🟦️.ts:39`): false "when its target directory is a private one". Here the lane is a pool lane and the build uses its directory, so the reason does not seem to hold (inferred). The effect is smaller than the name says: `store.environment` still carries root and wrapper, so `artifactCompilerEnvironmentV1` chains the cache anyway, but without what the lane adds (`:54`: lane id and root, focus, slots, toolchain, fleet variables). Whether such a build asks the fleet is not shown.

## 4. Smallest repair

Make it speak before changing what it does.

- `N/🧩️component-pass/🟦️.ts:1235`: when the chain is `{}` although `SEMIO_UNIT_CACHE` is not `off`, say once per build, en and de, "compiling without the unit cache" with the refusal (`SEMIO_UNIT_CACHE_REFUSAL`, which `unitCacheWrapperEnvironmentV1` would set as `unitCacheEnvironmentV1` does at `launch:135`), and count it.
- Then, if the log confirms the way out: require the cache for a release **profile** too, not only for the release build mode.
- Red cases: a store environment whose wrapper cannot be sealed → the line is said and counted (red today: nothing but the one refusal from the store); release profile with no wrapper → refused (if decided); wrapper present → the pass environment names it (guard); `SEMIO_UNIT_CACHE=off` → no line (guard).

What could go wrong
- Refusing release-profile builds stops a machine whose cache cannot be sealed; that is today's rule for release mode, but a wider one.
- wasm components and the release profile: the final link units are compiled here or offloaded as before; only the unit cache is concerned.
- Macros that record files: units whose dependency file tracks `SEMIO_COMPILER_RESOURCE_ROOT` are never stored (`unit-cache/📜️script.ts:461`), and the component pass always sets it (`:1235`). For crates with those derives, "none stored, none restored" is correct behaviour; it still writes a `miss` event.
- The source copy (`.l/…`): the key uses a snapshot frame and needs a matching receipt (`📜️script.ts:60-68`); a wrong frame gives misses, not silence.
