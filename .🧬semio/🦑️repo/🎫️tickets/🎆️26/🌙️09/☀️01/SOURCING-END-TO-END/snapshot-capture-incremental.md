# Incremental Snapshot Capture, Clone-Aware Overlay Admission, Memoized Lock Settlement, Churn-Tolerant Capture

## Profile (before, `SEMIO_REPO_PROFILE=tsv repo test-file`, machine load 7 to 8, 183k files)

| Phase | Time |
| --- | --- |
| `snapshot.lane.materialization` (lstat of every manifest entry on each acquire) | 12.5 to 16.9 s |
| `snapshot.base.advance` | 3.7 to 4.7 s (manifest load 0.13 to 0.2 s, write 0.15 to 0.3 s, native digest 0.8 to 1.2 s) |
| `snapshot.lane.refresh` self | 1.4 to 4.5 s |
| Whole capture reported | 19.3 to 29.8 s |

The native batch check (`--inventory-materialized-files-v1`) exists in source, but the installed `repo` binary does not know the flag, so every acquire fell back to one JS `lstat` per entry (about 55 to 70 microseconds each; async with 64 in flight only reached 7.4 s versus 10.2 s sync, `lane-verify-bench.ts`). The 153k directories make a directory-level shortcut useless. The manifest JSON rewrite is not the bottleneck (about 0.3 s).

## Changes

1. Bounded rotating materialization (`📸️snapshot/⏩️advance/🟦️.ts`, `🔣️.json`, schema `incremental.materializationBudget` = 8192). A lane sealed at its own generation, whose last full verification is younger than `fullVerifySeconds` (1800), checks the paths changed since plus a rotating window of 8192 entries (cursor in `<lane>.lane.json`, with `verifiedAtMs`). Otherwise, and after any whole re-clone, the full check runs. Every entry is therefore re-verified within `entries/8192` acquires (about 23) or 30 minutes. Added profile phases `snapshot.base.manifest.{load,write,digest}`.
2. Overlay admission (`🛠️dev/📸️cut/🪟️overlay/📏️short/🟦️.ts`, schema `Policy`): `sourceOverlayAllocationV1` charges clone volumes `files*4096 + 2% of bytes` over a 4 GiB floor, other volumes the full bytes over the 20 GiB floor. `sourceOverlayCloningV1` proves cloning with a mandatory-clone probe per device (APFS clonefile, Linux reflink). Windows and non-cloning volumes are charged as full copies (Node exposes no ReFS block clone, so that case is honest, not optimistic). The failing case (1,937,417,089 bytes, 182,830 files, 21,856,071,680 free) now needs 5.0 GB, instead of 23.4 GB. `withShortLandSourceOverlayV1` now takes `{bytes,files}`.
3. Writable overlays (`🪟️overlay/🟦️.ts`): the `cp` clone kept the cut's 0444 modes, which caused the `EACCES` on generated files. Every overlay file is now made owner-writable (0755 for executables, else 0644); the cut stays read-only (regression test asserts both).
4. Lock settlement memo (`checkout-snapshot/🔒️lock-settle/🟦️.ts`): per workspace key = sha256(toolchain identity `cargo --version --verbose`, path and bytes of every manifest, lock, toolchain pin and cargo config in its root plus the manifests reached through `path` dependencies). A hit restores the remembered settled lock and skips `cargo update`; only successful settlements are stored (512 kept, `<state>/s/.lock-memo`). Scoped selection and 4-way parallelism already existed and are unchanged; custom `ensure` ports bypass the memo unless one is passed.
5. Churn tolerance (`filesystem/🧾️observation/🔁️churn/📸️snapshot/🟦️.ts` `observeChurningTreeV1`, capture option `churn:"tolerant"`, used by the source cut): each file is cloned and hashed from the clone, kept only while its stamp is unchanged around the consumption (4 attempts), then only appeared, vanished or changed entries are re-captured for at most 6 listing rounds; no whole restart and no global quiescence. New option `closure` leaves every path outside the declared closure unobserved.

## Measurements (after)

| Run | materialization | Capture |
| --- | --- | --- |
| Warm lane, trusted window (`after3`) | 0.45 s | 4.7 s total (was 19 to 30 s) |
| Lane past its verification age or contended host (`after4`) | 7.5 s (full verify) | 104 s wall, dominated by host contention |

Churn (synthetic, `churn-tolerant.test.ts`): 240 files edited by 2 appends per consumed file; with finite churn the tolerant capture converged and every captured file equals both its clone and the live bytes; with endless churn it completed within the 6 rounds with every file internally consistent. The strict mode is the behaviour that loops in the live log. Lock memo: second settlement of an identical workspace made 0 cargo calls.

## Tests (`repo test-file`)

- Overlay `short.test.ts`: 6 pass (SQLite and Ajv admission fixture `short.json` `admissionCases`, clone probe, writable overlay of a read-only cut, existing wait and cleanup cases).
- Lock settle: 9 pass (new `memo.json` closure/key oracle in Python, memo skip).
- Advance: 44 pass (new rotating window and age test).
- Churn: 3 pass (finite, endless, closure).

## Not done / caveats

The bounded verification trades the exact per-acquire full check for a rotating bound; tampering with a lane file is repaired within 23 acquires or 30 minutes instead of at once. The native materialization worker needs a rebuilt `repo` binary to be used. The base advance remained 2 to 9 s under load and was only instrumented. Output `🗑️generated/incremental/` was kept.
