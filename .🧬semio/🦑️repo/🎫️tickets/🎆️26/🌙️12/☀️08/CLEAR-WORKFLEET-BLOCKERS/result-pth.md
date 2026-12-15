# Result PTH: path budget under the snapshot root, and AppleDouble litter

Status: investigated, NOT fixed. FLIGHT 84 landed 19:08 rc=1 (nothing flew) and FLIGHT 84b started with a freeze; no VIEW READY line appeared, so I edited no product file, no Cargo file, ran no cargo. Only read-only work, one `repo test-file` of the typecheck suite (output in `🗑️generated/pth/tf1.txt`, still promoting snapshots when I stopped; its verdict is not known).

## Done

### 1. Snapshot root and the 256 limit (findings)
- Root build: `checkoutShortParentV1` in `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts`. On the overlay volume it is `<home>/.lv/o/<4 hex>` (`💽️volume/🔣️.json`: directory `.lv`, bases `o`), then `/s/repo-N` for the source-snapshot lanes (`📚️library/🏗️build/📸️snapshot`) and `/c/<12 hex>` for the Cargo snapshots (`maximumRootCharacters` 160 in the checkout-snapshot schema). The root already is as short as the design allows: `/Users/ueli/.lv/o/3f08/s/repo-4` is 31 characters. A TS-only change here (TS twin only; no Rust builds this path).
- Measured longest repo-relative paths (git index, 355830 paths): 255 UTF-16 units, 317 UTF-8 bytes (a ticket path `.🧬semio/.../replica-publish-stall/coordinator-conflicts/deleted/...`). 933 paths exceed 200 units, 53 exceed 220, none exceeds 256 (`refusePathV1`, `PATH_LIMIT_UNITS_V1` = 256 already refuses them in the fleet). The whole live tree (not ignored or local) reaches 326 units only in ignored/local files (`.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright/...`, `🧾️runs`).
- Budget arithmetic: root + `/` + longest relative = 31 + 1 + 255 = 287 units under `repo-4`, 31 + 1 + 255 + more for the sandbox. So no snapshot root can keep an ABSOLUTE path under 256 while repo-relative paths may be 255 (it would need a 0-character root), and Windows MAX_PATH (259) is unreachable the same way. The project rule (256) is therefore a RELATIVE-path rule; the absolute budget is per platform (`pathBudgetV1`: win32 259 or 32766 with long paths in UTF-16, darwin 1023 UTF-8, linux 4095).
- The only absolute-path 256 gate in the typecheck code is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🏭️generated-inputs/📦️wasm-declaration.ts:31`: `record.length>256||file.length>256` on `resolve(live, record)` and `join(request.path, managed.file)`. Under `repo-4` with real producers (long `sourceOwner` such as `🧰️framework/...`) this is the check that raises "Exact managed Wasm declaration publication required" (GENERATED INPUTS); for the unit-test fixture (`lib/wasm`) the lengths are about 142 (tmp root) or 101 (`repo-4`), far below 256, so I could not reproduce the failure from the fixture alone and the verdict of my run is missing. The fix that follows from the arithmetic: judge the RELATIVE record and declaration paths with `refusePathV1` / `PATH_LIMIT_UNITS_V1` (shared with the boundary schema), and the absolute path with `absoluteUnitsV1(pathBudgetV1(process.platform, longPaths), live, relative)`; delete the literal 256.

### 2. AppleDouble litter (findings)
- The `._🟦️.ts` (4096 B, `Mac OS X` header) came from the journal of origin `g1-m20` (a fresh joiner, first boot): `put` at hlc 1797268927657 = 18:22:07 CET, first segment (`origins/g1-m20/segments/000000000000.jsonl`, sha256 ae954812...), the replica of g1-server materialised it into the live tree; the coordinator's removal was replicated as `delete` by g1-server (segment 1465, hlc 18:?? ... 19:00). So it was produced on m20, then replicated by us.
- Cause class (documented in `🤝️shared-worktree/README.md`, "Litter"): macOS puts the extended attribute `com.apple.provenance` on every file a process writes (the live file `...segments/🟦️.ts` carries it); a filesystem without native named attributes (NFS client, SMB, exFAT/FAT, many disk images) stores it as a 4096-byte `._<name>` next to the file. No mount option or `COPYFILE_DISABLE` avoids it (mount_nfs `nonamedattr` is already the default). The store `/Users/Shared/semio-store` is NFS-exported (/etc/exports) and every client write leaves `._*` (the live store holds `._activity.json`, `._head.json`, ... next to every origin file now). Our own tar path already disables it (`COPYFILE_DISABLE=1`, `--no-xattrs` in `fleet-fetch/📦️install`); the replica uses node `open/copyFile` writes and never creates `._` itself. Which exact volume on m20 holds its worktree could not be read (remote machine; only mesh gate verbs allowed): needs `mount`/`df` of the m20 worktree (operator).
- Gap in our code: `sharedV1`/`refusePathV1`/`LocalOnlyPolicy` (`🚧️boundary`) and the root `.gitignore` ignore `.DS_Store` (gitignore line 63) but NOT `._*`; `trust` scope `shared-source` excludes `._*`, the store compaction sweeps them, but the worktree scan, the replica `guarded` ignore (`🔁️replica/🟦️.ts:330`) and the Rust scan/materialise twins (`boundary/🔍️scan/🦀️.rs:71`, `🛬️engine-follow/🦀️.rs`) let a worktree `._*` through in both directions.

## Designed fix (not applied; to apply after a VIEW READY line, test first)
Schema first, `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🧬️schema/🔣️.json`:
1. New definition `LitterPolicy` const `{version:1, names:[".DS_Store"], prefixes:["._"], texts:{unshared:{en,de}}}` and a `litter` array of `{path, litter, note}` cases in `Fixture` and `🧪️tests/🧫️fixtures/🔣️.json` (vectors: `._x`, `a/b/._🟦️.ts`, `a/._dir/f`, `.DS_Store`, `x/.DS_Store`, `.dsstore` false, `a._b` false, `_x` false, `.._x` false, directory `._cache/f`).
2. TS twin in `boundary/🟦️.ts`: `litterPathV1(path)` (any component equals a name or starts with a prefix), checked first in `sharedV1`; `guarded` in `🔁️replica/🟦️.ts` adds it; `🛬️materialise/🟦️.ts:295` skips litter puts and deletes (never materialise, never delete a local litter file because of a peer event); scan skips it before refusal accounting.
3. Rust twin `boundary/🛂️policy/🦀️.rs`: `litter_path` read from the same schema const, used by `shared`, `🔍️scan/🦀️.rs:71`, `🛬️engine-follow/🦀️.rs`, `🔁️replica/🛬️materialise/🦀️.rs`.
4. Tests: vectors in TS (`boundary/🧪️tests/🟦️.ts`) and Rust (`🧪️tests/🦀️.rs`) from the one fixture; a materialise test (put of `a/._x` from a peer is not written, delete not applied), a scan test (a `._x` file in the tree is not an entry and not a refusal), third-party oracle: `git check-ignore` with a `._*` + `.DS_Store` pattern.
5. Producer: no switch exists on the macOS kernel; the policy above plus `compaction` litter sweep is the stop. In addition m20 (and any worker) must keep its worktree on APFS: add a doctor check (`statfs` fstype of the worktree root, `💽️statfs` already exists in `🥾️entry`) that warns when the worktree volume is not APFS/ext4/NTFS/xfs/btrfs.

Path budget (typecheck): replace the literal in `📦️wasm-declaration.ts` as described; law test (TS, `🔬️typecheck/🧪️tests` or the boundary tests): for every tracked path (`git ls-files -z`) assert UTF-16 length <= `PATH_LIMIT_UNITS_V1`, and for the snapshot roots `checkoutShortParentV1` of the overlay-volume case and of the posix and win32 fixtures assert `root.length + 1 + longestRelative <= pathBudgetV1(platform, longPaths).limit` with the longest relative path read from the schema (`maximumRelativeUnits`, a new field), so a new overlong checked-in path or a longer root fails the test, not a flight.

## Verified by
- Reading: boundary, checkout-snapshot, replica, README; journal segments of g1-m20 and g1-server; `git ls-files` measurement (script inline, python3); the wasm-declaration length arithmetic with `bun` (101 / 142 units).
- NOT run: any fix, any cargo, the typecheck suite verdict.

## Not done
- All product edits (frozen), the Rust twins, tests, law test.
- The failing GENERATED INPUTS test was not reproduced (my `repo test-file` was still promoting snapshots after 25 minutes behind another promotion, process 58120, not mine).
- Cause on m20 (which volume), needs an operator.

## INSTALL REQUEST (PTH)
After a FLIGHT with VIEW READY: Rust twin `boundary/🛂️policy/🦀️.rs` (litter_path, shared), `🔍️scan/🦀️.rs`, `🛬️engine-follow/🦀️.rs`, `🛬️materialise/🦀️.rs`, schema `🚧️boundary/🧬️schema/🔣️.json` (LitterPolicy). TS needs no install. Compile in the next cargo flight; the replica daemon must restart (restart-replica) to load the new policy.

## Coordinator order received (pending, nothing implemented yet)
Implement test-first once `FLIGHT 84b VIEW READY` (or later) is in coordination.md and the tf1 verdict is in: LitterPolicy (schema, TS and Rust twins, shared vectors, scan, materialise, engine-follow, sharedV1/guarded, doctor warning for a non-APFS worktree volume), the relative typecheck path gate (PATH_LIMIT_UNITS_V1, pathBudgetV1) with the `git ls-files` law test, and a sweep of existing `._*` litter in the live tree through the same policy (a litter sweep next to the compaction one, removing only files the policy names). Status at the last check: no VIEW READY line after FLIGHT 84 LANDED rc=1; tf1 still promoting snapshots (`📋️ledger/🟦️.ts`), no verdict.

## tf1 cancelled (coordinator order)
My `repo test-file` of the typecheck suite (pid 56353, run 20261214T180417978Z-56353-p7gv04) was cancelled with SIGTERM, rc=130; it and its children are gone. It gave no verdict. To re-run after the flight lands. PTH is idle until the strict VIEW READY line.

## Implemented after FLIGHT 84c VIEW READY (19:35) - written, NOT run (no cargo / test-file until the landing line)
Files (all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/`):
- `🤝️shared-worktree/🚧️boundary/🧬️schema/🔣️.json`: `LitterPolicy` (names `.DS_Store`, prefix `._`, `volumes` allow-list, en/de texts), `LitterCase`, `Fixture.litter` (required).
- `.../🚧️boundary/🧪️tests/🧫️fixtures/🔣️.json`: 12 shared `litter` vectors.
- `.../🚧️boundary/🟦️.ts`: `LITTER_POLICY_V1`, `litterPathV1`, `litterVolumeWarningV1`, `litterFilesV1`, `sweepLitterV1`; `sharedV1` and the scan candidate filter refuse litter.
- `.../🚧️boundary/🛂️policy/🦀️.rs` (`litter_path`, `shared`) and `🔍️scan/🦀️.rs` (Rust twin, same schema const).
- `.../🔁️replica/🟦️.ts`: `guarded` ignore refuses litter (so materialise answers `ignored` for a peer put/delete of litter through `refusalOf` -> `sharedV1`), and the first `walkLocalV1` of a replica runs `sweepLitterV1` once (sweep of existing `._*`/`.DS_Store` in the live tree through the same policy; `.git` never entered).
- Tests: `.../🚧️boundary/🧪️tests/🟦️.ts` (schema validation, vectors, third-party `ignore` oracle with `._*` and `.DS_Store`, sharedV1, scan, sweep, volume warning, and the path law: every `git ls-files` path <= `PATH_LIMIT_UNITS_V1` and the longest one under darwin/linux/win32 snapshot roots within `pathBudgetV1(platform,true)`), `🧪️tests/🦀️.rs` (litter vectors).
- Typecheck gate: `📚️library/🏗️build/🔬️typecheck/🏭️generated-inputs/📦️wasm-declaration.ts` no longer compares ABSOLUTE length with a literal 256; it refuses with `refusePathV1` on the repo-relative record and declaration paths and checks the absolute path against `pathBudgetV1(process.platform,true)`.

### Not done / open
- Doctor warning for a non-APFS worktree volume: the policy (`volumes`) and `litterVolumeWarningV1` exist, but the `repo doctor` fact/probe/rule (schema, TS and Rust twins, en/de rules) is NOT wired; it needs a file-system-type probe and cannot be verified before the landing. Do it as the next step.
- Nothing has run: after `FLIGHT 84c LANDED hh:mm` run `repo test-file` on the boundary tests and the typecheck suite (also the pending tf1 re-run), then the Rust boundary tests in the next cargo flight.
- Rust `🛬️materialise/🦀️.rs` / `engine-follow` need no change (they do not judge sharing; the Rust scan and `shared` do).

## Verified with plain bun (coordinator order), 3x
- Boundary TS tests (`🤝️shared-worktree/🚧️boundary/🧪️tests/🟦️.ts`): 87 pass / 0 fail x3, including the litter vectors, the third-party `ignore` oracle, the scan, the sweep, the volume warning and the path law over `git ls-files`.
- Doctor TS tests (`🩺️doctor/🧪️tests/🟦️.ts`): 12 pass / 0 fail x3 (schema validation of the new policy and facts, "every rule is exercised" law with the new rule, the mount vectors, the allow-list equality law).
- Replica TS tests (`🔁️replica/🧪️tests/🟦️.ts`): 90 pass / 0 fail x2 with the guarded litter ignore and the one-time sweep in place (same count as before).
- The earlier `tf1` verdict is still open; the typecheck suite itself waits for `repo test-file` after the landing.

## Doctor warning (written, TS side verified, Rust NOT compiled)
- Schema (`🩺️doctor/🧬️schema/🔣️.json`): `WorktreeVolumeFacts`, optional `tools.worktreeVolume`, policy `tools.nativeVolumes` (required). `🔣️policy.json` lists the volumes (equal to the boundary `LitterPolicy.volumes`; a TS law test holds both equal).
- Rule `tools.worktree-volume` (area tools, warn, fix kind ask `repo doctor`, en/de) in `📖️rules/🔣️.json`.
- Fixture: new case "the worktree lies on an exfat volume ..." in `🧪️tests/🧫️fixtures/🔣️.json` and its rendered report/en/both in `📄️oracle.json` (derived by substituting the rule texts into the path-shadow case; the Rust oracle test must reproduce it after the landing: if it differs, regenerate with the `zz_temporary_print_oracle_rows` helper).
- Rust: `analysis/🦀️.rs` emits the finding when `volume` is not in `nativeVolumes`; `🔌️ports/🦀️.rs` `volume_of_mounts` (twin of TS `volumeOfMountsV1` in `🔌️ports/🟦️.ts`); `🔎️probes/🦀️.rs` `worktree_volume` (darwin `mount`, linux `/proc/self/mountinfo`, win32 PowerShell `Get-Volume`) sets `tools.worktreeVolume`; Rust test `the_volume_of_a_path_follows_the_shared_vectors` runs the same `🧪️tests/🧫️fixtures/volumes.json` the TS test runs (9 vectors: darwin, linux with an escaped space, win32, none).
- The TS doctor has no probe module in the tree (only ports and the parser), so the probe exists in Rust only; the parser is the shared, tested twin.

## Compile after the landing (INSTALL REQUEST PTH, extended)
Rust: boundary `🛂️policy`, `🔍️scan`; doctor `🧮️analysis`, `🔎️probes`, `🔌️ports` and the doctor oracle test (`cargo check --tests` of `semio-framework-repo-doctor` and the repo-cli crate that holds the probes); then restart the replica. Risks to look at first: `split([',', ')'])` and `is_none_or` (needs the pinned toolchain to have them; `is_none_or` is already used in probes), the oracle text of the new case.
