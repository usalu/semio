# Why `repo cache gc` pulled the native dependencies bootstrap

## Root cause
- `readNativeRepoRecoveryPlanV1` (bootstrap/cli) is not involved: it only maps an explicit `repo run <native-deps>:<target>`; `buildOperationRequiresV1("cache")` is already `none`, so the cache kernel never calls `ensureBuildEnvironmentV1`.
- The real trigger is the tail of the collecting `repo cache gc`: `verifyToolsAfterCollection` in `build/cache-gc/command` (after the collection, for every non-dry-run, non-idle `gc`) verifies the tool registry (`runToolsVerifyV1`) and repairs it (`runToolchainsSetupV1`) from `build/tool-setup/command`. That module statically imports `commands/setup` and `caching/bootstrap/dependencies/native`, so the warden's bounded reclaims (`--reclaim=... --area=scratch,nx-tmp,rust-tmp,test-sandbox`) loaded and could run the native bootstrap, although those areas cannot remove any pinned tool path.
- Traced with `ps` during `repo cache gc --idle`: launcher -> door bun (`build/door/script.ts`) -> door loader bun -> kernel loader bun (entry `cache/ledger`), peaking at ~1.4 GB RSS in the door while it reads the captured implementation (`build:implementation-source`). `--idle` returns before the tool verification; it ran to exit 0 here and spawned no native step.

## Fix
- Policy (schema, not hardcoded): `verifiedAreas` (`rust`, `cargo-home`: the areas holding the pinned Cargo home) in `build/cache-gc/tool-pins/schema`.
- `cacheGcVerifiesToolsV1(only)` in `tool-pins`: whole collection or any selected pin-bearing area verifies; a bounded collection of other areas does not.
- `cache-gc/command` calls `verifyToolsAfterCollection` only when `cacheGcVerifiesToolsV1(cacheArgumentsV1(args).only)`.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛡️tool-pins/🧬️schema/🔣️.json`
- `.../🧹️cache-gc/🛡️tool-pins/🟦️.ts`
- `.../🧹️cache-gc/⌨️command/🟦️.ts`
- `.../🧹️cache-gc/🧪️tests/🛡️tool-pins/🟦️.ts` (new test: the warden argv skips verification; whole gc, `cargo-home`, `rust` verify; policy ids are valid areas)

## Tests
`repo test-file .../cache-gc/🧪️tests/🛡️tool-pins/🟦️.ts`: 14 pass, 0 fail.

## Not solved (follow-up)
The captured implementation closure of the cache kernel is 2800 modules (3689 captured files, 52 MB JSON), the actual source of the door's ~1.4 GB. Removing the tool-setup edge drops only 11 modules. Shrinking it needs the cache kernel's dynamic imports (remote-execution, snapshot, graph, cas, ...) split into separately captured kernels; `--idle` stays memory heavy until then.
