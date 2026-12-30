# `repo cache gc` blocked by the partition it collects

## Chain
1. `repo cache gc` (registry `📚️library/🎛️commands/🗂️registry`) runs through the script runtime into the TS build tool, owner `repository:build`, `🧹️cache-gc/⌨️command/🟦️.ts`.
2. Area collectors run first. `bazel-workspaces` goes to `collectBazelCacheV1` (`🔧️tools/🏗️bazel/📜️script.ts`), which opens the tools, dependencies and products images with `withExistingBazelStorageV1`. That opened them through `withExistingRepositoryCacheStoreV1`, a standard (charge-reserving) opening. The meter (`createNativeDirectoryMeterV1`, mode `recheck`/`quote`/`commit`) refuses an image whose measured tree is above its cap, even at 0 requested bytes: "Directory partition capacity exceeded ... 28945 MiB measured, 0 MiB requested". The `semio-actions` collector had the same defect (`openExistingStore`).
3. The refusal was recorded as the first failure of the script invocation, so every later process birth of the run ("bazel-outputs", "bazel-pool", "semio-actions", "generator-inputs") answered "Original process admission closed - first failure: ...".
4. Dependency retirement itself worked (6 generations retired, removal-only). Then `verifyToolsAfterCollection` found `cargo/home/bin` and `cargo/home/.global-cache` absent. The rust image had never been provisioned (`rust: 0 B`), so the collection had not removed them. The post-step nevertheless repaired through `repo tools setup`: that is why gc provisioned rustup, rust and wasm-pack at all. The `rustup` spawn was refused by the poisoned admission of step 3, which became the `Internal error` and exit 1.

## Fix
- Bazel and Semio collectors open their images removal-only (`withRemovalOnlyRepositoryCacheStoreV1`: zero-byte `reclaim` admission, never refused for an over-cap image, cannot reserve bytes): `🔧️tools/🏗️bazel/💾️storage/🟦️.ts`, `🔧️tools/🐙️semio/🔌️backend/🟦️.ts`.
- The tool-pins step records the pins missing before the collection (`missingBefore`). Tools that were already unprovisioned are reported ("never provisions them, run `repo tools setup`") and left alone; only pins the collection removed are repaired. Files: `🧹️cache-gc/🛡️tool-pins/🟦️.ts`, schema `🔣️.json` (new bilingual message `unprovisioned`), `⌨️command/🟦️.ts`.

## Tests
- `🧹️cache-gc/🧪️tests/🔓️self-block.test.ts`: the meter refuses `recheck` of a 28945/27826 MiB image and admits `reclaim`; the Bazel and Semio collectors open removal-only.
- `🧹️cache-gc/🧪️tests/🛡️tool-pins/🟦️.ts`: never-provisioned tools are not provisioned; a pin removed beyond the absent ones is still repaired.

## Remaining
- Dependency-generation retirement (`collectUnpinnedDependencyGenerationsV1`) and the whole gc are still TypeScript/bun; porting it to the native Rust `cache gc` path is not done. The Rust part already handles unit hashes, component runs and ticket target dirs. Port scope: the generation pin/lease protocol (`concurrentPinResourceV1`), the `dependencies.json`/`generation`/`pointer` layout under `.cache/b/d/m`, and the removal journal for interrupted removals.
- A failure inside one area collector still closes process admission for the rest of the invocation; a gc-scoped isolation of area failures would be the general hardening.
