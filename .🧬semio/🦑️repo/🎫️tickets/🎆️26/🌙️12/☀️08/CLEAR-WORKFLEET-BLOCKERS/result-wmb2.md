# WMB2 (13 Dec 2026): boot 37 and the below-hard backoff put live

## Done
- Waited for `FLIGHT 69 VIEW READY` (06:58). Merged on copies under `🗑️generated/wmb2/t37` and `tbo`: live equalled the scratch bases (hash list `livehash-0651.txt`), `patch` clean for both diffs; the mesh part of `below-hard-stuck.diff` dropped (boot 37 carries it, `bo-nomesh.diff`).
- 06:59 live: boot 37 (13 files: entry `bootVersionV1` 37 and the self-test race fix, mesh gate v7 with `ping` and probe, healer, command, texts, tests, fixtures) and the below-hard backoff (10 files in `host-capacity/🧹️disk-watermark` and `💽️disk`, product freeze was off, no flight running).
- DSK2 edited the same mesh files right after (tier 5 `build-images`): its change sits on top of boot 37 in the live files (nothing overwritten; live mesh has probe, ping and `imageFloorBytes`).
- Found and fixed a defect of my scratch: mesh schema `Policy.gateVersion` was 6 while the program says 7, so the entry suite failed 5 (gate/schema version pair refused). Live schema now 7 (line 41).

## Verified by (live tree, `repo test-file`)
- Entry 56 pass / 0 fail (381 s, after the schema fix; before: 51/5). Mesh with DSK2 tier 25 pass / 0 fail (probe 4/0, mesh-logins 2/0, healer 25/0).
- Below-hard: below-hard-stuck 4/0, collectable 1/0, stuck-refusal 1/0, watermark main suite, disk main suite, host-bound, worker-hard-run all pass.

## Not done
- Boot seal: no tree seal carries boot 37 yet. Seals are published by the daemon for its running digest (latest 06:49, boot 36, no DSK2 tier); I may not restart the replica, so the seal appears with the next daemon digest (flight 70) and the pin follows by itself. Until then workers get the files by replication only. Check later: `bootstrap/code/<newest>/files/.../🥾️entry/🟨️.mjs` says `bootVersionV1=37`; canary m03 first.
- Rust gate twin and `ping` fixture rows unrun (no cargo). Below-hard product files (warden) run only after the next flight.
INSTALL REQUEST (WMB2): flight 70 must take the 10 files of `below-hard-stuck.diff` outside mesh (host-capacity disk-watermark, disk) and, for the seal, the 13 boot 37 files.
