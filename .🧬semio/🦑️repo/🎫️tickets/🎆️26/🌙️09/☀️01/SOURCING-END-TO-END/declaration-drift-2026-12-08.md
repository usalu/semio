# Declaration drift law, 2026-12-08

Result: both tests of `🔬️typecheck/🧪️tests/🟦️.ts` pass (41 pass, 0 fail). `SEMIO_REPO_SEAL=promote repo cache status` promoted snapshot 26267379c4d3.

## Scanner failure: scanner bug, not a parse gap
`assembleGenerationStreamV1` sits in the `.mjs` as ` export function ...` with one leading space. TypeScript accepts that. The `scriptExportsV1` regexes (and the Rust `exports`) only matched `export` at column 0, so the function was missing from the script table. Both scanners now allow leading spaces and tabs on scripts only. Declarations stay column-0, because nested `export` in a `declare namespace` must not count. A fixture vector `indented` was added to the shared corpus.

## Declarations fixed (57 drift rows)
- slice-pool `🧱️limit`: `sliceAdmitsV1`, `sliceWorkerCapV1` added.
- slice-pool `🧵️process`: `capturedSliceLaunchV1` and type `CapturedSliceV1` added; the `captured` option added to `createProcessWorkerV1`.
- slice-pool `🧹️reap`: `listProcessesV1` arity fixed (1 to 2).
- `host`: `abandonServiceV1` added.
- `service/host`: `liveDescriptorsV1` added.
- `client/plan`: `originalWorkV1` added.
- `inputs/data/load`: `sourceInventoryLoadFailureV1`, `loadSourceInventoryImplementationV1` added.
- `inputs/data`: phantom `sourceInventoryLoadFailureV1` removed.
- `inference/coordinates`: about 40 exports declared, with the path constants re-exported from `paths` as in the `.mjs`. JSON documents are typed `Readonly<Record<string,any>>`, since their shapes are open. `WORKSPACE_OWNERSHIP.collections` is typed precisely.
- `inference/script-inputs`: `fieldAbsentV1` added.
- `generations/assembly`: `readGenerationExternalInputsV1`, `resolveGenerationExternalInputV1` added; the `progress` option added to `assembleGenerationStreamV1`.

## Open
`repo typecheck --declarations` still reports one drift (`assembleGenerationStreamV1`, "not exported"). That command runs the Rust scanner compiled into the native `repo` binary, which predates the Rust fix. `repo test-rust` could not run: "Repository Cargo cannot start natively... no capacity grant". So the Rust change is not compiled or tested. It needs a rebuild of the repo CLI, for example via `repo run repo-mcp:install`, which I left alone because it replaces the launcher.

## Files changed
All under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`:
- `🔬️typecheck/🧾️declarations/🟦️.ts`
- `🔬️typecheck/🧾️declarations/🦀️.rs`
- `🔬️typecheck/🧪️tests/🧫️fixtures/🔣️.json`
- `🏡️resident/🏗️composition/🌐️host/🟨️.d.mts`
- `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.d.mts`
- `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.d.mts`
- `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧹️reap/🟨️.d.mts`
- `🏡️resident/🏛️service/🌐️host/🟨️.d.mts`
- `🏡️resident/🚪️client/🛰️plan/🟨️.d.mts`
- `📥️inputs/📋️data/🟨️.d.mts`
- `📥️inputs/📋️data/📥️load/🟨️.d.mts`
- `🕸️graph/📥️inference/📍️coordinates/🟨️.d.mts`
- `🕸️graph/📥️inference/🧭️script-inputs/🟨️.d.mts`
- `🕸️graph/🕰️generations/🧩️assembly/🟨️.d.mts`
