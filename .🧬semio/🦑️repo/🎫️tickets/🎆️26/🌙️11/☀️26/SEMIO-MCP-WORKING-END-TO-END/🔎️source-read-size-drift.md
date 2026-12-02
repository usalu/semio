# Source read size drift

## Root cause
`process.source.read-bytes-exceeded` is raised by `admitted()` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/📖️read/🟦️.ts`. The maximum is the request's `maximumBytes`, which `admitCargoSourceBoundariesV1` (`…/🎟️admission/🟦️.ts`) computes per read as `maxSourceBytes - used + previousSizeOfThisPath`. For a path already read in the same unit that is the size of the earlier read (1809). A peer grew `authority/🦀️.rs` to 2978 bytes, the stat no longer fit the earlier extent, and the typed refusal became `source.boundary-exceeded` (breach) via `sourceBoundaryRefusalV1`. Nothing compared the stat with the earlier observation, so drift looked like a limit violation.

## Change
- Reader (`📖️read/🟦️.ts`): a per-reader `observed` map keeps size, mtime and ctime of the last stat per path, and survives retry resets. When `admitted()` refuses bytes or extent and the path was observed before with a different stamp, it throws `concurrentEditV1("identity", path, …, "snapshot")`. A first sight, or an unchanged file, keeps the typed refusal, so a genuine limit violation is still refused (after at most one extra snapshot when it grew past the limit).
- Admission (`🎟️admission/🟦️.ts`): `admitCargoSourceBoundariesV1` now runs `admitOnceV1` inside `retryOnConcurrentEditV1("snapshot", …)`: bounded attempts, backoff and bilingual EN/DE retry text come from the churn schema. A re-read of the same path in one closure that returns another length, or null, is a concurrent edit (`bytes` or `vanished`). The crate-refused wrapper passes concurrent edits through.

## Sibling audit
- `read-files-exhausted`: depends on counts, not on the file, no drift. Unchanged.
- `read-extent-mismatched` (expectedBytes): same drift class, covered by the reader change.
- Post-read breach (`used>maxSourceBytes`) after a re-read with a new length: covered by the re-read check.
- Descriptor, identity, bytes, length and ancestry checks inside the reader already raise `concurrentEditV1` with `read` rank.
- Other callers of `admitCargoSourceBoundariesV1` (build, wasm, cargo test, launcher, descriptor selection) inherit the snapshot retry. `admitCargoSelectionV1`'s hydration read goes through the reader with the policy maximum, so growth past it is first a concurrent edit, then a refusal if stable.

## Tests
- `📖️read/🧪️tests/🔣️.json` `drift` cases, schema `DriftCase`, test in `📖️read/🧪️tests/🟦️.ts`: 7 pass in the file, with the earlier long-running test excepted (below).
- `🧪️tests/🟦️.ts`: a source that moves once is admitted again from a new snapshot. 7 pass.

Pre-existing, unrelated: `oversized Source never allocates…` needs about 33 s of declared backoff and times out at bun's default 5 s; `neutral source admission fills every actual compiler unit…` needs a parent Script process invocation, so it fails outside `repo test-file`.

## Results under `repo test-file`
- `…/🎟️admission/🧪️tests/🟦️.ts`: passed, 8 pass, 0 fail (0.9 s). The "neutral source admission fills every actual compiler unit" test passes here; it only failed under plain bun for lack of the parent invocation.
- `…/🎟️admission/📖️read/🧪️tests/🟦️.ts`: passed, 7 pass, 0 fail (38.5 s). The "oversized Source never allocates its payload" test passes under the suite timeout. Its 33 s is the declared read-layer backoff of its second half (a file flipped on every continuation, "kept changing in all 6 attempts"), which my change does not touch; the earlier timeout was bun's default 5 s only.
- A file oversized on first sight never enters a retry loop: no earlier stamp exists, so the reader throws the typed `read-bytes-exceeded` RepoError, which is not a concurrent edit and is not retried. The extra snapshot happens only for a path seen earlier with a different stamp. No code change was needed.
