partial: freed ~3 GiB measured; the 30 GiB needs one decision on ~/.sinc/play (about 125 GiB resident, stale)

# DK1: host disk reclaim (12/04 ~12:50)

| category | path | GiB freed (df) |
|---|---|---|
| land overlay (clone) | ~/.l-H403/o/3f08/U2 | 0 (APFS clone, measured) |
| land overlay (clone) | ~/.l-H403/o/3f08/U3 | 0 (measured; fleet writes masked any gain) |
| stale scratch dir (Oct 25) | ~/.exact-d-art | ~3 (68 vs 65 free, fleet noise included) |
| stale land overlay root (Dec 3 02:46, unreferenced) | ~/.l-R5 | ~0 (clones; no measurable gain) |

Stopped deleting overlays: they free nothing. Not deleted (in flight): TY1, C1, SR2*, H440, H488 (B110101); LS1, RG1, FR1, TR, H481b, H388f4 (B115344); L11c, W3b, boot-RS12 have live processes. Ticket generated dirs older than 1 day total ~1.5 GiB, not worth it. ~/.bun cache, Library/Caches/semio, ~/.lv are under 15 GiB combined and each small.

Free now: /dev/disk3s5       926  832        66    93% 31355120 701191560    4%   /System/Volumes/Data (fleet writes outpace the cleanup; free fell from 80 to 67 GiB during this lane).

## The only 30 GiB-class candidate (not touched, needs owner decision)
- ~/.sinc/play: a Nov 22 checkout ("play") with six mounted fixed.dmg images under ~/.sinc/play/.cache/b/{l,o,d,t,p,r}/. No process uses it. Resident: r/fixed.dmg 123 GiB (117 GiB used inside, content from Nov 25-26), p 3.8, t 2.4, d 2.2, rest small; about 132 GiB total. du reports 292 GiB apparent.
- Reclaim needs: hdiutil detach the six mounts (disk21s1, 23s1, 25s1, 27s1, 31s1, 29s1), then rm the dmgs / ~/.sinc. Detaching and deleting it is outside DK1's candidate list, so I did not do it.
- Also ~/.lv.asif 12 GiB is the mounted ~/.lv (in use, leave). ~/.cache is 125 GiB, mostly cas.dmg and .cache/b images (off limits).

## Follow-up: cargo build-dir prune (coordinator step), result: nothing to prune
- ~/.sinc/play left alone as instructed.
- The shared cargo build dirs live inside the repo's fixed images (.cache/b/r/m/b, .cache/b/p/m, .cache/b/t/m). Measured: b/r 76 MiB, b/p/prototype 1.5 GiB (incremental 7 MiB), b/p/preparation 0.65 GiB, u/l 0.8 GiB, t/m/nx 1.1 GiB, t/m/native 1.2 GiB. Total about 5 GiB; incremental session dirs older than 3 h: 1. No 95 GiB build-dir exists any more (the 09/25 layout is gone).
- These images are fixed size, so deleting inside them cannot shrink the host footprint; resident sizes: d 11 GiB, p 16 GiB, r 11 GiB, t 8 GiB, g 4.5 GiB, n 1 GiB. The big host consumers are ~/.cache/semio/cas.dmg (about 144 GiB resident per ls -s, off limits) and ~/.sinc/play (protected).
- Nothing deleted in this step. Free now: 75 GiB; the 110 GiB target is not reachable from prunable data.
