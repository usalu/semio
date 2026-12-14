# 📝️ Lane sonnet-sync-refit (2026-12-13)

## Reverted files

`W/🧰️sync-guard/wave.py` (run 17:39, copy with a scratchpad path; 12-day window of the shared store) lists exactly 1 file, none in staffage:

| Path | Sent | Machine | Former checksum | Live written |
|---|---|---|---|---|
| `🧰️framework/🔨️modules/🗜️deflate/🛫️encode/⏳️cursor/🦀️.rs` | 12-13 12:59 | g1-server | `d6a1cf3e2c37bb6883c5be96dcf0eab7ac7112c3ea7a89126ef7565254daacc7` (12-13 12:55, g1-server, 19599 B; live 19270 B) | 12-13 12:59 |

This is outside staffage, same machine within 4 minutes: most likely an ongoing edit, not a sync reset. Not touched, owner must judge.

Staffage: no reverted file. However the 11 people of P-1/P-2 are in the old state although wave.py does not list them: the humans catalog files are not in the recent journal segments at all (all carry mtime 12-13 10:47, replication window), so wave.py cannot see them. They were found by digest against `R/🧾️refit-final.md`; the proven versions are still in the store as blobs (`/Volumes/semio-store/v1/blobs/<2>/<sha256>`).

## P-1 / P-2: restore from the store by checksum

Each file: claim (`sonnet-sync-refit`), disk digest checked to be the old one, blob checksum verified, copied through a temp file and renamed.

| Person | Old disk | Restored (proven) |
|---|---|---|
| construction-worker-with-shovel | c2b08eb0b8f2f8c3 | 0592c1de83074853 |
| person-sweeping | 7f6b2309fe61b721 | e2e731c18cfbb740 |
| sunbather-on-towel | d94d28d3c457545d | ea399647fc4a671e |
| waiter-with-tray | 75acbc815fb41e79 | 2f4cd97ce79fc0bc |
| worker-with-jackhammer | b29cd97234a6f7b3 | c3f521ce39076ab9 |
| cyclist (P-2, includes `brake-and-stop` and looping `pedal-cycle`) | de6ca618fb8a2629 | bff4b123d36645f2 |

## Restore deferred, claimed by another lane

| Person | Disk now | Proven | Claimed by |
|---|---|---|---|
| jogger | fa85e41b7a9dfbe7 | 609751d0e69ed08b (blob in store) | fable-balance-b |
| leaning-person | 7d7572c926c205e0 | 629c0ea13988efe8 (blob in store) | fable-balance-b |
| person-stretching | cf4f50cd69c0eff6 | 31dfbbd91ad2867a (blob in store) | fable-balance-b |
| traveller-with-rolling-suitcase | d74d7a936cbbb4bc | 0e30813c6e1d6d35 (blob in store) | fable-balance-b |
| parent-with-stroller | f99ed91425efd603 | a8d288b41caf8e71 (NOT in store; only the op reproduces it) | fable-gaits-cow |

Do not copy the blob over these (it would erase clip edits). Apply `R/🧰️refit-D/ops/<id>.json` onto the current file after the claim is released (`refit.ts <id> --ops ... --out`, as `applied.sh` does), then `D/table.sh` and `D/prove.sh`. As of this writing all five are still unchanged on disk (old digests), so the claim holders have not landed clip edits yet.

## Proof

See section "Proof results" below (table.sh of the six restored runs in the capacity queue, `D/q.sh` name `sync-table`; check-only of the ops on the five deferred ones, name `sync-applied`).
