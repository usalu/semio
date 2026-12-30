# 🧠️ Promoter memory: "Tooling publication exceeded its memory reservation"

Patch: `promoter-memory.patch` (checked with `git apply --check`, not applied). Scripts: `promoter-memory-measure.mjs <store> current|copy`, `promoter-memory-scan.ts <store>` (needs the patch applied).

## Cause
`collectNamedContentsV1` (`sealed/📤️promotion/🟦️.ts`, new in the 05:45 version, absent in HEAD) reads every `<digest>.json` of every entry with `readFileSync(..,"utf8")` and keeps the matched substrings in a set. A substring keeps its whole text alive.

## Measured (bun 1.4.2)
- 13 manifests, 57 MB: live heap 119 MB while the set is held, 14 MB after dropping it; with copied names 10 MB.
- Store: 368 manifests, 4645 MB (largest 72 MB, old base64 shape), 9419 distinct names; 57 manifests (2419 MB) add a new name.
- Patched chunked reader over all 368: peak RSS 212 to 245 MB, about 2.4 s.
- One new manifest: 5015 files, 49.8 MB of source bytes (what the shared read generation holds).
- Patched copies of the state and guard tests: 19 pass.

## Inferred
- The current code would hold several GB (2419 MB of text at the measured factor of about 1.85).
- The collection runs at most once a minute, synchronously, so the guard samples only after it; the kernel that is stopped is the one that collected, which is why it differs between attempts.
- The footprint of the failed runs is not in the logs.

## Decision
Release, no child process per kernel: the shared read generation is small (about 50 MB) and gives all kernels one moment of the tree; a child per kernel would lose that and repeat the reads and would still run the same collector.

## Open
- The store is above its 2 GiB budget, mostly old-shape manifests. Nothing was deleted.
- Not type-checked; trampoline, capacity wrapper and promotion changes only transpiled; no promotion was run.
- The group worker and explicit `promote` verification still use one signal for all entries.

## Follow-up: store over budget, one signal per entry (`store-trim.patch`, not applied)
- Why the collection does not trim (measured): all 80 large superseded manifests are protected by the partition groups. A group row per (door, kernel set) keeps its current and two earlier generations for ever; rows of start shapes nobody commits any more still name snapshots from 06th to 16th December.
- Fix: in a store over `maximumBytes` the collection retires the oldest stored generations; they may protect at most half the budget, the newest complete one always. Live pins are unaffected.
- Simulated read-only on the real store: 31 generations, 11 kept; group-protected 4065 MB becomes 1068 MB (store 4434 MB, budget 2147 MB).
- The group worker and the `promote` verification take `due.signal()` per entry.
- Checked in a scratch copy: new tests, partition, group, verification, foreground capacity pass; store suite 29 of 31 (one old, one only in the copy); changed files type-check without errors.
