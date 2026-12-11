# Announced outputs: atomic replacement and failure semantics (2026-12-10)

## Findings
- `restoreUnitV1` (unit restore) already writes a temporary sibling and renames it over the destination; after it `serve` calls `linkCargoNamesV1`, which relinks the Cargo name (`-<cargo hash>`) through `linkCargoNameV1`: temporary with pid and random suffix, `rename` over the target (an existing identical link is left alone). Neither ever leaves the name absent.
- The only non-atomic replacement of an announced output was the canonical convergence rollback: `stashFilesV1().restore()` used `copyFileSync(copy, path)`, which truncates and rewrites in place (a reader sees a short or half-written file). Now `replaceFileV1` (temporary sibling, rename over).
- The canonical adoption runs inside the wrapper, before the wrapper returns 0, so it finishes before Cargo emits `compiler-artifact`. The observed race is therefore a different writer of the shared lane: a concurrent Cargo run that clears the unit's old outputs (Cargo deletes a unit's outputs before it runs rustc) until its own wrapper has relinked them. Replacement atomicity cannot remove Cargo's own deletion, so the observer must treat absence correctly.

## Semantics (native-build provenance observer)
- An output that a completed, successful invocation (status 0, not cancelled) announced must exist. It is never recorded as an absent fact and never pinned.
- If absent when observed, `announcedOutput` waits with a bounded poll (10 ms doubling to 1 s, 60 s in all; `SEMIO_NATIVE_BUILD_ANNOUNCED_WAIT_MS` overrides it, used by the test), checking cancellation (`port.checkpoint`) and reporting progress (`control.onProgress`) at every step, and says one bilingual line (`native-build.announced-output-waiting`) naming unit and path.
- If still absent: refusal `native-build.announced-output-missing` (code `failed`, en+de) naming the unit (`package_id`), the path and the waited seconds. It is a failure of that invocation, not a provenance race.
- Failed or cancelled invocations and non-announced candidates (`internal` names, dep-info) keep the immediate absent observation. Prefetch (announce time) is unchanged.
- The earlier fixed ~3.4 s `retryOnConcurrentEditV1("read")` wait (`landed`) is removed.

## Files
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts` (`announcedOutput`, `announcedOutputWaitV1`, `artifact(value, announced)`, unit map in `write`)
- `.../🏗️native-build/📖️texts/🔣️.json` (two keys en+de)
- `.../🏗️native-build/🧪️tests/🟦️.ts` (late/re-created output, never delivered fails the unit with its name, failed invocation still immediate)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧿️canonical/🟦️.ts` (`replaceFileV1`, used by `stashFilesV1.restore`) and its test
- `.../🧭️remap/🧪️tests/🔗️link-names/🟦️.ts` (stale Cargo name replaced by rename, holder keeps old bytes)

## Tests
- `repo test-file` native-build tests: 46 pass, 2 fail (`captured native artifacts: nonzero` / `empty`), the same two that failed before this change (documented in `provenance-absent-input-race.md`).
- unit-cache `🧿️canonical` tests: 7 pass; `🔗️link-names`: 4 pass (incl. the new one).
- Not covered: a live concurrent Cargo run clearing outputs; the next Sourcing launch is the end-to-end check. The pinned-bun fallback was not needed.
