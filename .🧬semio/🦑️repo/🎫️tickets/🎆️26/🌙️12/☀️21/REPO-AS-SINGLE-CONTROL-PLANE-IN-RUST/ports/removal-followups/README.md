# removal-followups

Three follow-ups to image-receipts. **It changes deletion order: needs a second reading by sync-ready.**

`sh apply.sh` checks, `sh apply.sh --apply` applies.

## 1. Stop after each single unlink
New law `removal-stop.test.ts` (+ `.json`, schema `RemovalStopCase`): a real 33 MB image, the real removal code of
`removeSettledNativeImageV1` and of the direct branch of `retirePersistentNativeFundedChildV1`, stopped after unlink n,
then opened again. 7 cases: born anew, nothing adopted, nothing left over; no image bytes once the first unlink happened.
Oracle: SQLite. With torn recovery disabled the law fails (0 of 7).

## 2. custody.json under the shared image lease
`recordCompilerImageCustodyV1({directory,leaseDirectory},control)` is now async, holds the shared lease and records
nothing in an absent directory. Callers (`🏪️parent.ts`, `⚓️active.ts` reregister) hold no exclusive lease on that image:
parent holds none there, and reregister already takes the same shared lease in `publishCompilerImageCustodyRowsV1`.

## 3. Unfinished removals: the order changed instead of adding a second deleter
No cleanup saw them as native: `repo cache gc` counts a directory as an image only with receipt AND backing, and the
removing code is only reached again by opening that image. (Funded sibling directories are also reached by
`sweepOrphanSiblingDirectoriesV1`, `.cache/b` births by the leaked-births sweep; other image directories by nothing.)
Removing the receipt first also destroyed the only proof that we made the directory. So the order is now
backing, stage, custody, root, receipt (both removal paths):
- a stop keeps no image bytes;
- what stays carries the receipt, so the next exclusive opener retires it, and no new code is allowed to delete;
- old leftovers without receipt (from before this patch) carry no proof: unknown, kept.
You asked for the cleanup to name and finish them; this removes the cost instead. If you still want the cleanup to
report the tiny remainder, say so.

## After the second reading
- MUST: the funded child's `committed` is now `compilerChildCommittedV1` (image pair AND stage receipt); law in
  `leftover-adoption`: remainder with rows published is retired, attach never called.
- SHOULD: a recorded custody returns before the lease is taken.
- Dependency setup: it failed as suspected (old size in the leftover receipt refused the first run). It now returns
  when the backing is absent, like for an absent receipt; law `⚙️setup/🧪️tests/remainder`.

Known until the report patch: doctor's missing-image list does not name the remainder.
Known: the early "does it fit" check is skipped for a remainder.
Known until the report patch: cache gc of the compiler image says "failed" instead of "absent".

## Writers of the stage receipt (`substrate-birth.json`, funded child)
One production writer: `publish` of `createFundedDarwinCompilerBirthPortV1` (`🌱️birth/🎛️owner.ts`), through
`stageFundedDarwinRustCompilerSubstrateBirthV1` (temporary file + rename). It holds, from
`withFundedDarwinCompilerChildSetupV1`: the exclusive rust compiler partition lease, the exclusive
`native-fixed-image:<child>` writer lease of the creator (`authority.check`), the funded reservation of the parent
store and the host commitment. `stageDarwinRustCompilerSubstrateBirthV1` (unfunded) has no production caller.
Removers: the two removal paths above (exclusive image lease), torn retirement and terminal whole retirement (both
exclusive).

## Checks (tree copy, sandbox)
- removal-stop 7/7 three times; receipt-interleaving 5/5; funded-retirement 16/16 (its order expectation updated);
  funded-creator 9/9; custody-record 5/5; dead-birth 5/5; leftover-adoption 5/5; preflight 7/7; ensure 3/3;
  names check 10/10.
- cache/🧹️retirement 57/3 and contract persistent 0/1: same old and new.
- backing-probe 8/1 (`actual owned lsof`): same old and new, the sandbox.
- `reverts-live.py` names two lines of image-receipts: both are the two removal functions, rewritten on top of it
  (its rechecks are kept, receipt-interleaving 5/5).
- `📍️layout/🧪️tests/🟦️.test.ts` 1 fail: `private-repository-parent-too-deep`, the copy's path (not the patch).
- after the second reading: leftover-adoption 6/6; remainder 4/4; custody-record 5/5; dead-birth 5/5; ensure 3/3;
  preflight 7/7; names 14/14; `⚙️setup` 11/1, same as before (`private-repository-parent-too-deep`, the copy's path).
  Its two source laws got the two new ports.

## Strict presence (third round)

Only a missing entry is absent (`💾️storage/👁️presence`); any other failure is unknown and removes nothing.

- a compiler leftover whose proof cannot be read answers `unknown`: the cause is printed, the refusal says nothing
  was detached, moved or removed (`unreadable-proof.test.ts`, real `chmod`);
- used by: `compilerImageCommittedV1`, `compilerChildCommittedV1`, the custody record, `compilerImageMountedV1`,
  `⚙️setup`, the command's existing-receiver, unpublished and settled-removal checks.

Other places where "false" or "caught" led to a removal, repaired here:

- `compilerImageGeometryMatchesV1`: an unreadable receipt counted as another geometry (retire);
- `observeNativeTornReceiverV1`: an unreadable receipt counted as `invalid`, so a complete image was dropped as torn;
- `attachCompilerImageV1`: an unreadable backing counted as "not attachable" (retire); it is now opened first.

Left as they are:

- an `hdiutil attach` that fails for any other reason still retires a compiler leftover (by design: it must attach);
- `captureResourceLeaseCandidateV1` answers "not published" while a lease database has a side file;
- `existsSync` on a directory after a birth or creation (release of a lease, no removal of data).
