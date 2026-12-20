# Storage and policy blockers, round 9

Blockers: g1-m04-5, g1-m16-343, g1-m10-491, g1-m12-886. Logs read from `/Users/Shared/semio-store/v1/origins/<origin>/`, the numbers of `partitions.json` of each origin and the live `ready-log-dependencies.txt` of m03 (21:22Z).

## 1. g1-m04-5 "Directory partition capacity exceeded" (61x, 3 origins): two causes, one message

The fingerprint hides the numbers. The current logs of m03 and m06 name them (the detail text was added today), the old log of m04 holds them as raw DATA.

### 1a. m03, m06 (macOS): an image over its cap cannot be opened for the growth that cures it
- m03: `.cache/b/d/m: 31991 MiB measured plus 0 MiB requested exceed its 27826 MiB cap`; m06: `33665 MiB` against `32768 MiB`. Log line `Store dependency image growth failed ... Original process admission closed - first failure: Directory partition capacity exceeded`.
- The dependencies build is refused by the typed overflow, the round 8 growth (`🪴️image-growth`) derives the step from it and opens the whole-image maintenance. That opening recovers the charge through the metered port: `recheck`/`commit` at 0 bytes run `gate(0)`, and `gate` refuses a tree that is over the cap. The growth that raises the cap was refused for the overflow it cures, so it never ran, on every retry.
- Fix: the queued maintenance takes `access: "standard" | "removal-only"` (`🏪️store/🟦️.ts`); `removal-only` recovers the charge through `removalOnlyNativeStoragePortV1` (reads, deletes, admits zero bytes, never refused for an over-cap tree). The growth opens its maintenance `removal-only`. Standard access of every other caller is unchanged.
- Test `🪴️image-growth/🧪️tests/removal-only.test.ts` (2 pass): both incidents with their real numbers: the metered port refuses, the removal-only port admits, the overflow plans a growth that covers the deficit, a removal-only quote of bytes is refused, and a wiring law (growth opens `removal-only`, the store passes `removalOnly` to the reservation).

### 1b. m04 (Linux, SteamOS directory partitions): a whole-filesystem charge cannot sit beside the files a partition holds
- Numbers of the old log: `filesystemBytes 2146435072, maximumPhysicalBytes 2147483648, usedBytes 33562624, requestBytes 2146435072`. This is the `diagnostics` partition `o` (2 GiB, no authored artifact charge, so its charge is the whole filesystem, `capacity - 1 MiB`). `partitions.json` of m04 shows `o/m` holding one file of exactly 32 MiB (33554432 allocated) and no journal or receipt: the charge was never created, every attempt refused. The same 32 MiB shape sits in `d/m` (33554799 bytes in 3 files). On macOS `o/m` holds 8 KiB (journal and receipt).
- Rule C of the meter (`used + request <= cap`) is right for a spot write but wrong for the ceiling of an owner's charge: the declared slack between filesystem and cap is 1 MiB, any partition that holds more than that beside its owners can never quote a whole-filesystem ceiling. The sum of all charges is already bounded by the journal against the capacity, and the real use is re-checked by every `commit`.
- Fix (schema first): new meter mode `quote` in the `MeterRequest` schema of the directory protocol (`📁️directory/🧬️schema/🔣️.json`) with its English description; `createNativeDirectoryMeterV1` admits a quote while the charge fits the filesystem and the measured tree is within the cap, and adds nothing to the running estimate. The owner charge (`acquireNativeStorageOwnerBodyV1`, the cache charge) states its ceiling with `quote`; spot reservations keep `reserve`. The port type knows the mode; the removal-only port still refuses every non-zero request.
- Test `📁️directory/🧪️tests/🧾️quote/🟦️.test.ts` + `🔣️.json` (3 pass, SQLite oracle): the m04 numbers are admitted as a quote and refused as a reserve, a quote above the filesystem and on an over-cap tree is refused, no residue after a quote (commit, recheck and a 1 MiB reserve pass), malformed quotes are refused closed.
- Not established: what writes the 32 MiB file in the Linux partition roots. The fix does not depend on it, but whatever writes it is not named in this round.

## 2. g1-m16-343 "Original cache charge disagrees with global policy" (47x, 2 origins)
Already fixed in the tree by the heal of the previous round (`OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/products-charge-mismatch.md`): the receipt quote was written once and never followed a changed recorded capacity (host-share refit, growth, rebirth); `repositoryCacheChargeVerdictV1` and `healRepositoryCacheChargeV1` re-quote a charge held by no State and no unsettled row at the opening, held charges refuse with `{partition}`, `{receipt}`, `{policy}` in English and German. The sightings are older than that code (old text without numbers). Verified here: `heal.test.ts` 2 pass, `host-share.test.ts` 3 pass. The budget side of the "one source" is `repositoryPartitionEnvelopeV1` (round 7), which the quote of 1b does not touch (the charge bytes stay `maximumArtifactBytes`, so no receipt drifts through this round).

## 3. g1-m10-491 "disk-watermark-policy-invalid" (8x, 4 origins)
- Detail on m13, m14: `"/floor is required"`. The schema of the disk-watermark policy gained `floor` (and `images`) while the replicated policy JSON of those workers did not have it yet: a lag of one file against another, not a fixture left behind. Schema and policy of the tree agree now (checked: reading fills, drops and waives nothing). The Rust twin includes both files in one compile unit (`💽️disk/🦀️.rs` `include_str!`), so it cannot skew. The m10 log of the same blocker is the same class one level up (`Export named 'unavailableHostSampleV1' not found`, a module newer than its importer).
- The tolerant read (`evolveToSchemaV1`, new module, new `readDiskWatermarkPolicyV1`) was already in the tree. Gap found while testing it: a policy file that lacks `platforms` (waived at the root) crashed the order check with a raw `TypeError`; it is now the typed `disk-watermark-policy-invalid` refusal (`/platforms is required`).
- Test `🧹️disk-watermark/🧪️tests/🌱️skew.test.ts` (4 pass): the authored pair needs no evolution; dropping any root property is tolerated except `platforms` (typed refusal); an unknown property is dropped; a malformed value and an inverted order keep their typed errors; the Rust twin includes the same files.

## 4. g1-m12-886 "Image is still attached or held by another process after 120 s" (32x)
- Cause (reproduced on this machine, lsof 4.91): `lsof -F pc -- <file>` prints a file-set `f<fd>` line after every `p`/`c` pair. The census parser required `p`,`c` pairs only, so any holder at all (including the own process, which the probe excludes by pid) made `requireNativeImageCensusV1` throw "Incomplete holder census", and `held()` fails closed on that: the backing counted as held for the whole 120 s deadline of `waitNativeImageBackingFreeV1`, then the resize was refused.
- Fix (in the tree from a parallel edit of `🔁️detach/🟦️.ts`, verified here): the census ignores `f` lines; empty and torn censuses stay refused.
- Test added `🔁️detach/🧪️tests/🔭️backing-held.test.ts` (1 pass, real `lsof`, darwin): own holder is free, a foreign process holding the file is held, the wait ends when it ends. The existing detach suite passes (27).
- Other `lsof -F` readers (`fleet-collect/🔌️real`, `orphan-images`) parse by line prefix and are not affected.

## Not done / not verified
- No worker run: all four fixes reach the workers with the next promotion; m04-5 (1b) in particular is proven only against the numbers of its log and the meter, not against a Linux partition.
- `repo typecheck` was not run for the touched files (memory warden). Files load and run under bun.
- Two failures in `🧱️fixed/🧪️tests/🟦️.ts` ("selects every declared desktop platform" and "disposable fixed retirement ... directory backend") expect the Linux directory backend and fail on this macOS host; not related to this change.

## Files changed
Below `🧰️framework/`:
- `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts`, `📁️directory/🧬️schema/🔣️.json`, `🔌️port/🟦️.ts`, `🟦️.ts` (quote mode and owner charge)
- new `📁️directory/🧪️tests/🧾️quote/🟦️.test.ts`, `📁️directory/🧪️tests/🧾️quote/🔣️.json`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts` (removal-only maintenance access)
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/🟦️.ts`, new `🪴️image-growth/🧪️tests/removal-only.test.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts`, new `🧹️disk-watermark/🧪️tests/🌱️skew.test.ts`
- new `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🔭️backing-held.test.ts`
