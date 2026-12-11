# Provenance "Current directory roster changed" in shared lanes (2026-12-09)

## Evidence
- Log `🗑️generated/cutz-4.log` line 25577 (and the snapshot retries at 33073-33078): `Current directory roster changed: .../p541fad/wasm32-wasip2/prototype/build/wit-bindgen`, then "Original resource admission closed - first failure: ...".
- The directory is the build-script root of one package. The discovery step in `native-build` (`observe.entries(owner)`, `build/<package>`) lists it and looks into every `<fingerprint>/out` for dep-info. The listing was recorded as a sha256 of all names/kinds in `CurrentPhysicalOwnerV1.directories` and re-listed at `recheckStructure` (receipt staging and session close); any difference threw (`filesystem/observation/current`, `directoryEntries`). Other cargo runs of the shared lane add new `wit-bindgen-<hash>` directories at any time, so the hash differed although nothing this invocation depends on changed.

## Exposure audit of the same recheck
- Roster digest: affected (this failure).
- Directory stamps (mtime/ctime) in `enumerate`: the listing is rejected and retried when the directory's mtime/ctime changed between its start and end. In a lane that is being written this can exhaust the retry budget without any real inconsistency; same exposure.
- Absent paths (`missing`): already handled (`provenance-absent-input-race.md`), not a roster fact.
- File claims: handled by the clone snapshot (`provenance-immutable-snapshot.md`). Nothing else in the recheck compares directory metadata or sizes of directories (file size/mtime are only fast-path identity, never a refusal).

## Decision
A roster directory cannot be cloned cheaply, and verifying against a stored copy of the listing is exactly what failed, so the claim is narrowed instead: in shared lane roots the observed listing is stored as `name -> kind + symlink target` and the recheck requires every observed entry to be still present and unchanged. Entries other writers add are no dependency of this observer. Removal, replacement by another kind, or a changed symlink target of an observed entry is still refused ("Current directory roster changed"). The claim is not rewritten on success, so the observed facts stay the ones the receipt recorded (`observedEntries`).
- Entries observed but irrelevant to the outcome (a sibling fingerprint another run deletes) would also be refused; that is deliberate: the observer read it during discovery, and a conservative refusal keeps the restart path correct. Narrowing to "entries actually read" is unnecessary because additions are the only churn cargo produces in these roots.
- The listing stability stamp check keeps `dev`/`ino` identity of the directory but ignores mtime/ctime in shared roots: POSIX guarantees that entries unchanged during a read are returned, entries vanishing mid-listing still fail the per-entry `lstat` (retried), and additions are benign by the rule above.
- Outside the shared roots (private lanes, source trees) behavior is unchanged: exact digest equality and stamp stability.

## Files
- `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts`: `DirectoryClaimV1`, `entryStampV1`, `shared`, `retained`, `directoryEntries`, `enumerate`.
- `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🧫️snapshot/🟦️.ts`: `PhysicalSnapshotsV1.shares` (root itself or below). No new imports.
- Tests `📁️current/🧪️tests/🧫️snapshot/{🟦️.ts,🔣️.json,🐍️.py}`: four roster cases (sibling added passes; depended-on directory removed, replaced by a file, swapped for another name refused) with the verdict computed by the Python oracle, and a control that outside the shared roots an addition is still refused.

## Results
`repo test-file` `🧫️snapshot/🟦️.ts`: 5 pass, 0 fail. Neighbouring files: see the final message.
