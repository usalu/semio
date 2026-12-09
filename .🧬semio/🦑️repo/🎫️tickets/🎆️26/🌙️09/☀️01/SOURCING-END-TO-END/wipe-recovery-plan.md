# Wipe Recovery Plan and Results (2026-12-08)

Scripts (this folder): `wipe-recovery-load.ts` (journal loader), `wipe-recovery-plan.ts` (dry run, writes `🗑️generated/recovery/plan.json`), `wipe-recovery-apply.ts`, `wipe-recovery-verify.ts`, `wipe-recovery-pending.ts`, `wipe-recovery-inspect.ts`. All use the journal module's own readers (`readNewestSnapshotV1`, `readEventSpansV1`, `blobPathV1`, `winsV1`). Nothing was deleted anywhere.

## The wipe in the journal
- Pre-wipe state = newest snapshot (`1796697665040-000000-g1-m11`, 990,036 entries) folded with every retained event of all 20 origins (93,691 events after the snapshot cursors).
- Delete burst (origin `g1-m06`): 83,420 deletes, first `1796713489372-000000-g1-m06` (07:04:49.372Z = 08:04:49 CET), last `1796713572347-000303-g1-m06` (08:06:12 CET); a 36 s pause between 08:04:50 and 08:05:27. Four seconds after the lane capture at 08:04:45.
- Restore burst: `g1-m06` puts with `base null` in batches of 256 from 08:06:39 CET on. It is still publishing (about 20 paths/s), so the restore backlog is not finished.
- Between capture and the first delete the journal holds exactly one event: `g1-m03` put at 08:04:47 (`assembly.rs`).

## Scope and rules
Paths examined: 83,430 (delete burst plus restore puts) plus 256,294 pre-wipe live paths outside the burst, checked for absence (650 absent).
Restore puts are recognised as `g1-m06` puts after the burst whose sha equals the lane file (`~/.lv/o/3f08/s/repo-2`), also when their `base` is non-null (stale-republish re-publications).
Target = newest legitimate event (pre-wipe version, or a later non-wipe, non-restore peer event); restore only if it is a put, differs from the disk in hash or exec bit, no legitimate event is newer than the first restore put, the disk content is a known older version (never unknown local work) and the blob exists with the right size and hash.

## Plan: counts per class
| class | paths | action |
|---|---|---|
| intact (disk equals newest pre-wipe/legit version, mode equal) | 83,407 | none |
| restore-edited (lost edit, restore put overwrote it) | 1 | restore |
| restore-absent (existed before, absent now, never deleted) | 4 | restore |
| skip-later-legitimate-edit (peer or own edit after the restore started) | 17 | none, see below |
| skip-link (pre-wipe entry is a link) | 1 | none (`CLAUDE.md`) |
| left out: absent but not in the lane at capture, so not on disk at wipe | 650 | none |
| deliberately deleted before the wipe / legit delete in window / blob missing / unknown local content / mode only | 0 | n/a |

Samples
- restore-edited: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/assembly.rs` (g1-m03 `556a2cfecc` at 08:04:47; disk and fleet held the older `5556171565`).
- restore-absent: `--print/seen.json`, `-vV/seen.json`, `T/js-dependency-build-latency-2026-12-08.md`, `T/repo-import-gate-stale-closure-2026-12-07.md` (all pre-wipe puts, wipe-deleted, missing from the lane).
- left out (650): 630 under `units/sealed/e8b14fe0d81d9155/` plus `units/sealed/.leases`, `units/sealed/pointer-89c293e2539029ab.json`, `👴️leutwiler/💤️realparts-of-powers-z-n/*`, `🧫️fixtures/🧫️diff-only-law-gate/🫧️lanes`. Last journal events 2026-11-13 to 2026-12-01, no deletes, absent from the lane, no wipe delete: not caused by the wipe. Listed in `plan.json`; I did not restore them.
- Peer deliberate deletes after the capture, correctly absent and left alone: 5 `GET-PROCEDURAL-3D...probe-*.ts` (g1-m02, 08:05:25) and `B073614.q` (g1-server, 08:11:26).

The 17 `skip-later-legitimate-edit`: 6 are re-published restore puts or own edits that already equal the disk (fine). 11 are real peer edits made after the capture and overwritten by the stale restore put, which the peers already republished (g1-m02 x8 at 08:18, g1-m12 x2 at 08:17, g1-m03 `Cargo.toml` at 08:18): the newest journal event is the correct content, but this machine's disk still holds the stale lane content because its apply lags behind its restore publishing. I left them to the apply (`wipe-recovery-pending.ts` lists the lag).

## Apply
`apply-log2.txt`: 5 files written from the store blobs (sha256 re-verified before writing, mode 0644 as the events say) after re-checking that the disk was unchanged since the plan and no newer non-restore event existed. `repo ./📜️script.ts touch --stdin` handed the 5 paths to the daemon.

## Results
- Verify (`wipe-recovery-verify.ts`): all 5 paths re-hashed equal to the planned pre-wipe sha256, mode 644.
- Journal publication: `assembly.rs` still shows the stale put as newest, the 5 recovered paths are queued behind the restore backlog of `g1-m06` (head `1796714655797` at 08:25 and still moving). They publish once the daemon reaches them; re-run `node wipe-recovery-verify.ts` (last column) to confirm.
- `git status --porcelain` lines: before 10,370, after 10,372 (`D` 163 to 161, `??` 377 to 381, `M ` 2194 to 2193, `MM` 568 to 569). Breakdown files: `🗑️generated/recovery/git-status-{before,after}.txt`.

## Could not be recovered
- Unpublished local edits on any machine made between the lane capture (08:04:45) and the wipe, or in flight in publish queues of other machines: the journal never saw them, and `.cache/f/lost` / the conflict ledgers hold nothing from that window (only `package.json` of g1-m03, a normal conflict at 08:14:11 whose winner is current).
- Peer edits made after the wipe and then overwritten by stale restore puts are not lost (11 paths above): the peers' republish carries them. Pending apply on this machine.
- Files that the restore resurrected although a peer had deliberately deleted them after the capture: none found.
- Not touched: 650 paths absent before the wipe, 1 link.
