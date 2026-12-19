# Store generation rewrite (g1-server-918, substance of g1-server-895)

`placeholder-and-store-identity.md` concluded for g1-server-895 "already fixed (comparison too strict on mode and change time), no source change". That was wrong: the comparison was never the cause. A writer really replaced a published generation file.

## Evidence

- Run log `.cache/f/runs/20261218T130531958Z-12145-skewqj/output.log` ends with `Immutable Store input named identity changed: j/07c216e0176dc54f1c7e/patches/0.patch expected [dev,ino 1901590840, ..., mtime 1797602198544931619] actual [dev,ino 1902076235, ..., mtime 1797602198544000000, ctime 1797603239374232106]`. New inode, same size and mode, link count 1, modification time cut to whole milliseconds, change time 17 minutes after the file was staged.
- Bun's `fs.cp`/`utimes` with a `Date` is the only thing here that yields a millisecond-truncated copy of a nanosecond mtime (measured: `copyFileSync` gives "now", `cpSync(preserveTimestamps)` gives `.544000000`). `bun install` itself does not touch `patches/` (measured on a scratch project).
- Fingerprint on disk: in `.cache/b/d/m/j` the highest-numbered `patches/N.patch` of nearly every generation (also sealed ones, `067de`, `07dcfab`, `9a2a`, `9b22`, `c205`, `c870`, and `a9e79` while this ticket ran) has a millisecond mtime, a new inode, and a change time equal to the mtime of its `patches` directory. The replacements come in bursts in name order (06:15, 15:13:59 to 15:14:22, 15:42), right after `repo cache gc --idle` runs (15:13:26 to 15:13:29).

## Writers of `j/<generation>/...`

| Writer | Kind | Touches published generations? |
| --- | --- | --- |
| `stageJavascriptDependencyDescriptorGroupV1` (storage) | creates a fresh absent generation, then verifies every input (`Fresh absent Store generation required`) | creates only |
| Bun installer | writes `node_modules`, `w/<n>` outputs | no input file |
| `adoptJavascriptDependencyInstalledTreeV1` (adopt) | `cp` of donor `node_modules`/`w/<n>` into a fresh absent target (`force:false`) | no |
| fleet-fetch install restore | refuses when a root exists, extracts into absent roots | no |
| `unshareJavascriptDependencyPatchedCacheV1` | private copies inside the Bun package cache only | no |
| `sealJavascriptDependencyGenerationV1` | chmod of directories | no inode change |
| collection/retention (`collectUnpinnedDependencyGenerationsV1`), removal-only reclaim, leaked-image reaping, sealed snapshot promotion | removal or other trees | removal only |
| **CAS adoption place `dependency-installs`** (`.cache/b/d/m/j`, mode `reflink`, `build/🗄️cas/🧬️schema`) | every file of at least 64 KiB, unused for 10 min, is replaced by a copy-on-write clone of a stored object: temporary clone, `chmod`, `utimes(info.atime, info.mtime)` (a `Date`, so milliseconds), `rename` over the file | **yes: this is the rewriter** |
| **dedupe target `dependency-generations`** (`ledger/🎚️machine/🔣️policy.json`, partition `dependencies`, directory `j`) | same clone-and-rename for files of at least 1 MiB unused for 1 h | **yes, same hazard** |

`repo cache gc` runs the CAS adoption (and `repo cache dedupe` the census). Both skip files younger than their quiet time only; a generation under installation (17 minutes here) is older than the 10 minute quiet time, so the staged `patches/0.patch` (155 645 bytes) was cloned between staging and the final `store-input-replay` verification. The `tool-installs` place already excludes `sdk` and `nx` with exactly this reason ("their owners authenticate the exact inode and change time of every file while a reader holds them"); the dependency store has the same property and was never excluded.

## Fix

- Schema first: the place `dependency-installs` is removed from `Adoption.const.places` of `build/🗄️cas/🧬️schema/🔣️.json`, and the dedupe target `dependency-generations` from `ledger/🎚️machine/🔣️policy.json`. Nothing in the cache rewrites a file below `.cache/b/d/m/j` any more; the generation store is created once (a fresh absent directory, enforced by the stager), sealed on publication, removed only whole by retention/reclaim, and a damaged generation is repaired by a new generation (new content key), never edited.
- The identity check `javascriptDependencyAnchorKeptV1` is unchanged and stays strict (same device and inode, permission bits that only shrank, same link count, size and mtime).
- Not done, deliberately: staging in a hidden directory and publishing by rename. Generation creation is already create-fresh-or-fail and the receipt anchors (inodes) survive a rename, but the Bun install, the binding paths and the descriptor group all address `j/<generation>` directly, so the move would touch the whole producer; with the rewriters gone it adds no protection against the observed fault. Recorded as a follow-up.
- Docs: `📓️build-guide.md` (EN and DE) no longer lists `dependency-generations` and states that published generations are write-once.

## Tests

- `build/🗄️cas/🧲️adopt/🧪️tests/🔒️write-once/` (`🟦️.ts`, `🔣️.json`): two generations carry identical 70 000 byte `patches/0.patch`, `patches/1.patch` and `package.json`; three concurrent `adoptCasV1` runs over the declared places of the real policy while a reader loop compares the full stamp (dev, ino, mode, nlink, size, mtime ns, ctime ns) every millisecond; no stamp ever changes, no place contains the store, and the control place `bun-cache` is still scanned. On the old policy the clone replaces the generation files on a copy-on-write volume and the test fails.
- `build/🧹️cache-gc/🧪️tests/dedupe-policy.test.ts` (+ `dedupe-policy.json`): the retained dedupe targets no longer include the generation store, and a SQLite-oracle law asserts that no dedupe target and no adoption place lies in or contains `.cache/b/d/m/j`.

## Repair of this machine

Generation `07c216e0176dc54f1c7e` still carries the cloned `patches/0.patch` (new inode). It cannot satisfy the stored stamp; the next `dependencies ensure` stages the generation anew only when it is not reusable, so the run result below is the verification.

## Follow-up: run 20261218T144538801Z-15673-10bixz (exit 1 after about 2.5 h)

- No `identity changed` refusal: the write-once fix holds; g1-server-918 resolved.
- New failure `Current exact relative path descriptor changed` (child `.cache`), blocker g1-server-1048 (resolved). The `.cache` is the shared workspace `.cache` (first step of the path walk, not a per-package directory): peers and commands add runs, leases and receipts to it all the time. `withDirectoryPath` (`filesystem/🧾️observation/📁️descriptor/🟦️.ts`) compared the full identity (size, link count, mtime, ctime) of every ancestor against the stamp issued at listing, so any entry added to `.cache` between listing and walk refused the sync (retried twice, then failed). Fix: ancestors are compared by device, inode and mode (`sameArtifactRelativeAncestorV1`); the final directory the caller holds stays exact. POSIX path only; the Windows walk uses its own facts model and is untouched. Test: `descriptor/🧪️tests/🪜️ancestor-churn` (churn in `.cache` and a middle directory tolerated; replaced ancestor and a changed final directory still refused).
- Duration: the log shows two cold ownership walks of about 1.2 M entries (at 4 600 s the second walk started again), `store-input-replay` 1 900 s, `installed-paths` 2 100 s, `workspace-edges` 900 s, and read rates falling from 5 000/s to 36/s at load average 60 to 70 on this host. The ownership index (30 MB, `generation/*.ownership.ndjson`, written 17:52) only exists since the end of that run, so earlier runs, which died before writing it, always walked cold; a rerun can seed from it. The host load is not something the sync can fix; the rerun log shows whether the index is used.

## Result

Final run (`SEMIO_LANGUAGE=en repo dependencies ensure`, with the ancestor fix in the snapshot) exited 0, no identity or descriptor refusal. Runs 2 and 3 did not exercise the fix: run 2 used the sealed snapshot promoted before the edit, run 3 lost the promotion race.
