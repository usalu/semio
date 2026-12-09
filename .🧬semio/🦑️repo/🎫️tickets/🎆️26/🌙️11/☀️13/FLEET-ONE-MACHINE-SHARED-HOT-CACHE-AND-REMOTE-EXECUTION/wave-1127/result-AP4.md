ready to land (needs a bootstrap, see section 4): AP1a2 now fixes the real cause of the apply read-back false failure and of the TS2345 refusal; AP1c2 and AP1d2 are rebased onto it. NOT queued yet, on purpose.

# AP4 result (12/07)

## 1. Cause (one root for the typecheck refusal, the read-back false failure and a silent lost-update)

`repo` runs from a sealed implementation snapshot. Its loader (`.🧬semio/🦑️repo/⚡️cache/implementation/<entry>/*.loader.js`, `capturedRead`) replaces `fs.readFileSync`, `fs.readFile` and `fs.promises.readFile` for EVERY path that is part of the snapshot: it answers with the snapshot bytes, not the bytes on disk. The land closure (land/*, gates, command, batch, snapshot, resident command, rust-change json, ...) is in the snapshot. `repo land` uses `readFileSync` to read the LIVE tree as data (the file hash of the base check, the "live" side of the three-way rebase, the apply read-back, the rollback point, `checkout`/`delete`). For a file of the snapshot every one of these reads returns the snapshot bytes:

- **Read-back false failure.** After the apply, `landLiveHashV1` reads the image bytes (old content), compares to `after`, throws `apply.verify-failed` ("no longer has the landed content"), although live holds `after`. This is why batch-end verified TC3a/RX3a as fully landed on live (B230935, B210613, B211439, B223438, B203319): nobody changed the file, the comparison reads a different byte source. Only files of the land closure fail, which is exactly the list in the incident (land command, snapshot, resident command, rust-change json, gates). It is not the batch comparison, not the rebased content, not a timing race: so retries alone cannot help.
- **Rebase drops other landings' hunks (this refusal).** `--rebase` merges (stage base, stage content, `readFileSync(live)` = snapshot bytes). Hunks that a peer landed after the snapshot (TP1c: `skip.earlier-red` in texts json, `failFast` in gates) are "theirs = old" and are silently reverted. Repro of the AP1a2 refusal: `repo land check --rebase` prints "Rebased texts/🔣️.json and batch (3-way merge)" although both live files equal the stage bases (bun call of the same code against the live tree prints no rebase); the scratch overlay then holds texts json WITHOUT `skip.earlier-red` (111adb.. vs live c5eb..), so `gates/🟦️.ts(326)` fails TS2345. `repo stage typecheck` passes because it does not rebase. A plain `repo land check` (no --rebase) says `Stale base` for exactly these two files, the two files TP1c changed after the snapshot.
- **Rollback writes snapshot bytes into live.** The rollback point reads `before` with `readFileSync`: a failed batch rolls back to the old snapshot version of every image file.
- **Lost update that is live right now.** TC3a's landing rebased gates against the snapshot: live `gates/🟦️.ts` (sha 5591345970, 23:41) = TC3a's after minus TP1c's `failFast` doc/field and `ports.failFast` skip line (hunks 64-65, 326). Live `🧺️batch/🟦️.ts` (19:58) still passes `failFast:true`, so live batch has a type error now (it is one of the "12 errors elsewhere" in `stage typecheck`). AP1a2 restores the gates file (see 2).
- `SEMIO_REPO_SEAL=live` no longer exists (`Expected SEMIO_REPO_SEAL=sealed|promote`), so no landing can avoid the shim today.

## 2. Fix (stage `/Users/ueli/semio-wave-sp/1207/AP2/a`, 9 files, bases = current live sha256, `base/` holds the live bytes)

- `land/🟦️.ts`: new `landReadLiveBytesV1(path)` (open + fstat + read loop, `null` on ENOENT/ENOTDIR, throws otherwise). The shim does not touch descriptor reads. Every live read of the land tool goes through it: `liveHash` (base check), `landCheckoutV1`, `landDeleteV1`, `landVerifyChangesetV1`, the rebase `theirs`, the apply `previous`, the rollback point `before`, and the AP1a2 read-back (`landVerifyAppliedV1`, the old `readLive` is removed). The stage-local reads (`tree/`, `base/`, rollback cache) are not in the image and stay `readFileSync`.
- `🔬️gates/🟦️.ts`: restored to TC3a's after (live + the lost failFast hunks); TC3a's own landing then merges cleanly (identical edit).
- New test `🧪️tests/🪞️sealed-read/🟦️.ts` (5 tests): `mock.module("node:fs")` emulates the loader (`readFileSync` of a given path answers captured bytes). Red before the change (`landVerifyAppliedV1` returned `diverged` for a correctly landed file, `landReadLiveBytesV1` missing); green after: base check hashes live bytes, rebase merges onto live bytes and keeps the newer hunk, read-back confirms, absent file is `null`, a directory throws. Independent oracle: sha256 via `node:crypto`; the merge oracle is `git merge-file`.
- AP1a2's own read-back retry / three-way tolerance / rollback of the failing row stay (they cover a file that a peer or generator rewrites right after the apply: retries absorb transient unreadable or swapped reads, the three-way check accepts a disjoint edit in other hunks; an edit that touches landed hunks, or a generator that rewrites the whole file, still refuses and rolls back). They would NOT have cured this incident: all five files were quiet.
- AP1c2 / AP1d2: `land/🟦️.ts` rebased 3-way onto the new AP1a2 content; their bases chain (c base = a after, d base = c after), unions still equal `pd`.

## 3. Proof

- Reproduction: `repo land check --rebase` on the old AP1a2: typecheck FAILED, `Rebased ... (3-way merge)` x2, overlay texts json lacks `skip.earlier-red`.
- Red/green: `bun test` of `🪞️sealed-read` 5 pass, 0 fail after (all fail before); `🔁️read-back` 2 pass, `🔁️shared-file` 2 pass, `land/🧪️tests/🟦️.ts` 78 pass (earlier run on the same tree minus the later gates/test edits).
- `repo stage typecheck` of AP1a2: `passed, 63 files (56 importers)`; before the gates restore it showed `batch(170): failFast does not exist` (the live regression).
- AP1c2/AP1d2: only their land/🟦️.ts was re-merged (clean ); a chained stage cannot typecheck alone on live (needs AP1a2's limits), the union was not re-run: re-run the AP2 union proof (pd) before they land.
- Not done: a full `repo land check` of the final tree (the machine is at load 25-32, a single stage test took 20 min in the queue). The gates run again in the landing.

## 4. Why it is not queued and how it lands (decision for the coordinator)

The tool that would land AP1a2 is the sealed OLD tool. Its read-back of AP1a2's own image files returns snapshot bytes, so the landing fails the read-back and its rollback restores snapshot bytes over 8 live files (the damage described above). So a queue run of AP1a2 is harmful, as is any batch that carries a land-closure file, until the fixed tool is the sealed one. Bootstrap, no queue, no train:

1. `python3 T/🧰️scripts/AP4/apply-ap1a2.py` is a dry run (checks every live sha256 equals the stage base: 9 files ok at 00:20). `--apply` writes the 9 tree files atomically (tmp + rename), nothing else.
2. then `SEMIO_REPO_SEAL=promote repo` once (promotes the live tool, so the sealed image is the fixed one), then land AP1c2 and AP1d2 through the queue as usual (`head.py ... AP1c2 AP1d2`).
3. Until step 1 the train should hold every stage that touches the land closure (GR1a, CC1a, CL1b, S2b, OV2a, OPS2e depend on AP1a2 already). Stages outside the land closure land fine.

I did not run `--apply` or edit the queue: it is a direct write of live files outside `repo land`, which needs your go.

## 5. Follow-ups

1. Same pattern, not in AP1a2: `🔁️recheck/🟦️.ts:58 liveDigestV1`, `📒️baseline/🔬️typecheck/🟦️.ts` (`sourceOf`, hashes of closure files) read the live tree with `readFileSync`; for image files they see the snapshot. Stage them with `landReadLiveBytesV1` once AP1a2 is live.
2. Audit the lost updates: every landing logged "Rebased ... (3-way merge)" on a land-closure file since the seal switch (tonight) may have dropped a peer's hunk the way gates lost `failFast`. Compare each such file against its landed predecessors; the gates file is repaired by AP1a2.
3. Law for the sealed loader: a test that fails if a land/gates module reads the live tree through `readFileSync`/`readFile` (grep law on the land closure).
