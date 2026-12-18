# Fleet native-stage faults (g1-m07, g1-m13, g1-m02)

## g1-m07: `request.kind` (reference 67f2f3bb)
- Stack: `adoptGreenRepoReleaseV1` -> `greenPayloadPresentV1` -> `builtArtifactsInputsV1(request)` with `request` undefined.
- Cause: `greenSelectV1` returns `order` as payload identities (binary + release + dispatcher), while the adopt loop looked the receipt up by `binary.sha256`; the lookup returned undefined and the `!` hid it.
- Fix (already in the live tree when I looked, by another agent, `🔨️build/🟢️green/🟦️.ts`): lookup by `greenPayloadIdentityV1`, all payload members (dispatcher included) restored and published, contract record written atomically.
- Verification: `repo test-file` on `🟢️green/🧪️tests/🟦️.ts`: 14 pass (the dispatcher test names the adopt lines on failure).
- m07 still shows the old lastFailure (22:58 UTC); its stage is running the new attempt (`adopted stage native`), so it heals when that attempt ends.

## g1-m13: "Original underlying placeholder directory required" (reference 4bdcfd6b)
- Earlier native fault there was the Node pin mismatch (24.15.0 vs 24.22.3); the pin in the native bootstrap schema is now 24.22.3 (fixed by someone else). The latest failure is in `dependencies` (code `source-transient`).
- Stack: `fixedPersistentState` -> `nativeStorageAttachedV1` -> `observeNativeDirectoryStateV1`. The directory-partition anchor names an original empty placeholder that neither root nor volume is any more.
- Existing self-heal (`nativeFixedPartitionVerdictV1` -> `rebirth` -> `"unpublished"`) is decided before the interrupted-swap recovery. While a swap is pending the placeholder check reports "interrupted", never "lost", so the verdict is `open`; `recoverNativeDirectoryV1` then settles the swap into a lost state and the attached check throws.
- Fix: `💾️storage/🧱️fixed/🟦️.ts` `fixedPersistentState` re-decides the verdict after the recovery and answers `unpublished` (rebirth path) unless `existingOnly`.
- Test: `🧱️fixed/🧪️tests/🔒️existing/recovered-placeholder.test.ts` (1 pass): verdict `open` before recovery, `rebirth` after, result `unpublished`, call order verdict/recover/verdict. Self-heal suite (4 pass) unchanged.

## g1-m02: "Case-sensitive host filesystem required for a directory partition" (21d6df69)
- `birth-3db690...` is not the compiler lane. It is the retained mounted birth of the 8 GiB `t` tools partition (contents `m/r/<hash>/toolchains`, `m/native/cmake`, `m/bazel`, the capacity equals `t`; `retain-mounted` verdict renames a partition whose root is another device's mount to `birth-<digest>`). It is never adopted because adoption only looks at the funded placement (`repositoryFundedDarwinCompilerPlacementV1`, parent budget partition `darwinCompilerParent`, child below its sibling directory); `repositoryFundedDarwinCompilerPresentV1` is false, so `withRepositoryCompilerStoreOwnedV1` opens the case-folding directory partition `r` and refuses.
- The lane is only born by `provisionDarwinCompilerSubstrateV1` (`repo tools setup all`, MCP staging). The ready loop's `tools` stage is skipped while `native` fails and `native` runs `repo-mcp:install`: circular. The declared way out is the native cargo fallback in the install (`📦️release/🛟️native-fallback`, `compilerPartitionUsableV1`), which is in the live tree. m02 still ran the older sealed snapshot (its promotion failed at 01:30 UTC with the then missing `🧲️group` module, now present); the stack line numbers (`compiler/🟦️.ts:104`) are from the old build.
- Not changed: no code change for the lane birth (a real hdiutil birth cannot be verified from here and the lane lane is another ticket's owner, see `SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/install-case-sensitive-partition.md`). m02 heals through the fallback once the new sealed snapshot is promoted; the lane stays unborn until a `tools setup all` runs (needs the `tools` stage, i.e. native passing).
- Leak to clean later: the retained 8 GiB `birth-3db690...` mount (5.7 GiB free in it).

## Files changed
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🟦️.ts` (m13)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🧪️tests/🔒️existing/recovered-placeholder.test.ts` (new)
