# Dec 8 half-landed exports (written Dec 10)

Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` (`B`) unless noted.

## Missing and fixed
1. `B/🌐️remote-cache/🧠️memory/🟦️.ts` lacked `remoteCacheRecycleDueV1`. Added `remoteCacheRecycleDueV1(hardSinceMs|undefined, nowMs)`. It is due when the process has been at the hard level for at least `recycleAfterSeconds`; the sidecar passes `hardSince`, which is set on a hard record and cleared otherwise.
2. The schema `🧬️schema/🔣️.json` got `Policy.recycleAfterSeconds` (600), en and de `Texts.recycle` with `{seconds}` and `{sheds}` (the sidecar's fields), a `RecycleCase` definition, and a description sentence. The module still only decides; the sidecar performs the hand-over.
3. Tests in `🧪️tests/🟦️.ts`: boundary cases (null, equal, 1 ms short, exactly due, long past), the bilingual text, and a Python-oracle comparison. The oracle `🧪️tests/🐍️.py` now also answers `recycle` cases.
4. Duplicate keys, found by scanning every JSON for duplicate object keys, because the bundle imports JSON:
   - `B/🏡️resident/🧬️schema/🔣️.json`, `ServiceStatus.properties.sliceWorkers` was defined twice (`SliceWorker`, loose inference, and `SliceWorkerStatus`, strict). I kept `SliceWorkerStatus`, because it matches the 11 keys that `👷️slice-pool/🟨️.mjs` emits, and removed the first property and the orphan `SliceWorker` definition (nothing else referenced it).
   - `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`, `alone` was declared twice with identical content. I removed one.
   - Other duplicates, in test fixtures only (not on the bundle path): `🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json` and `🔬️test-file/🧭️runner/🧪️tests/🧫️fixtures/🔣️.json`. Left untouched.

## Import scan (TS under 🧰️framework with mtime of Dec 8 or later)
This is a regex scan, so re-exports and comma-declared consts were checked by hand. The dependencies/storage `ownershipWalkCheckpointedV1` is already fixed. Remaining genuine gaps are all imports from test files whose implementation has not landed. None is on the `puzzle-js:test` bundle path, and I did not change them because the intent is unclear:
- `🤝️shared-worktree/🔁️replica/🪤️deletion-guard/🧪️tests/🌪️scenarios.ts` imports `resolveHeldV1`, which does not exist anywhere.
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🧪️tests/🧷️consumers.test.ts` imports `nativeImageConsumersV1`, which does not exist.
- `B/../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/📏️tree/🧪️tests/🟦️.ts` imports `assertCargoGcRemovalV1`, `cargoGcRefusalTextV1` and `cargoGcRefusalV1`. The target `📏️tree/🟦️.ts` is from Nov 20.

## Results
- `🌐️remote-cache/🧠️memory/🧪️tests/🟦️.ts` via `repo test-file`: 16 pass, 0 fail.
- `SEMIO_LANGUAGE=en repo run @semio-tech/puzzle-js:test`: started in the background. The log is `🗑️generated/h8-run-test.log`. The result is not included here.

## Touched files
- `B/🌐️remote-cache/🧠️memory/🟦️.ts`
- `B/🌐️remote-cache/🧠️memory/🧬️schema/🔣️.json`
- `B/🌐️remote-cache/🧠️memory/🧪️tests/🟦️.ts`
- `B/🌐️remote-cache/🧠️memory/🧪️tests/🐍️.py`
- `B/🏡️resident/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`

## Run result (update)
`repo run @semio-tech/puzzle-js:test` no longer fails with "Bundle failed": the log has 0 occurrences, and execution ran about 85 min. It ended with exit 1 inside the Nx run (`puzzle-plugin:wasm:prototype` child failed, exit 130 for the Nx run), which is a separate failure unrelated to the bundle. Log: `🗑️generated/h8-run-test.log`. `publication-authority-audit` was not run.

### Next blocker (not fixed, intent unclear)
`@semio-tech/puzzle-plugin:wasm:prototype` fails with `SyntaxError: Export named 'runRepositoryCargoTestsV1' not found` in `📚️library/🏃️process/🦀️cargo/🎟️admission/🟦️.ts` (Dec 7 22:56). That file exports `runRepositoryCargoTests(packages,cwd,invocation,extraArgs,env)`, while `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🧩️guest-io/🟦️.ts` (line 13 and 34) calls `runRepositoryCargoTestsV1({manifestPath,packages,cwd,extraArgs,environment},policy,repoRoot,invocation,...)`. The signatures differ. The admission file also uses names it does not import (`getWorkspaceRoot`, `cargoPackageSelectionsNearV1` and others), so it looks like a half-finished cargo-admission refactor. The dashboard dispatch test also mentions the V1 name.
