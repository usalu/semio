# 🧹️ Audit DK1: Reclaimable Disk on /System/Volumes/Data

Read-only audit. Nothing was deleted. Scans used `nice -n 15 du -x`. Clone-likely trees are marked `clone`, because APFS clones make `du` overcount. Raw outputs are in `🗑️generated/DK1/`.

State at audit: `/dev/disk3s5` 926 GiB, 838 GiB used, 43 GiB free, 96 %, 31 M inodes used.

## Table (sorted by size)

| Path | Size (du) | Owner / purpose | Safe to delete | Why |
|---|---|---|---|---|
| `~/Library/Caches/semio/land/3f08bbea4d32/overlay` | 44 G (`clone`) | land overlays H85 to H89, Nov 27 | yes, after check | Five overlays, 9.2 G apparent each (sum exceeds 44 G, so clone overcount). No process references them (`ps` snapshot). No train.log mention. Freed bytes may be less than 44 G because blocks are shared. |
| `~/Library/Caches/semio/land/3f08bbea4d32/rollback` | 49 M | land rollback points | no | Rollback points for landed stages. |
| `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR` | 34 G | scratchpad of another session (H-lanes) | unsure | Holds lanes H384 (10.9 G), H351 (10.7 G), H395 (9.2 G), H337 (3.9 G), which are not landed (H384 last run rc=2). Smaller lanes are unverified. Session owner must confirm. |
| `~/Library/Caches/semio` (rest, excluding land) | 5 G | fleet caches | unsure | `typecheck` 3.4 G, `repo` 1.0 G, `execution-targets` 848 M. Rebuildable, but in use by the build train. |
| `/Users/ueli/Documents/semio/.cache/b` | 38 G (`clone`) | repo cache, DMG partitions per memory | unsure | Largest: `d` 12 G, `p` 7.8 G, `r` 4.5 G, `t` 3.8 G, `g` 3.0 G. `b/t/m/bun` is running. Do not touch while processes use it. |
| `/Users/ueli/Documents/semio/.cache` (rest) | 2 G | `f` 1.9 G, `test-sandbox` 17 M, `scratch` 13 M | unsure | Check owner first. |
| `~/Library/Caches/com.todesktop.230313mzl4w4u92.ShipIt` | 1.4 G | app updater cache (Claude) | unsure | Updater cache, owned by the app. Not ours to delete. |
| `~/Library/Caches/copilot` | 945 M | Copilot cache | unsure | Third-party cache, rebuildable. |
| `~/Library/Caches/com.google.antigravity` | 412 M | Antigravity cache | unsure | Third-party cache, rebuildable. |
| `~/Library/Caches/bun` | 380 M | bun cache | unsure | Rebuildable. |
| `~/Library/Caches/electron` | 327 M | electron cache | unsure | Rebuildable. |
| `~/Library/Caches/Homebrew` | 164 M | brew downloads | unsure | `brew cleanup` is the right tool. |
| `~/Library/Caches` (other, under 150 M each) | about 1.1 G | misc app caches | unsure | Low value. |
| `~/.rustup/toolchains` | 7.9 G | rust toolchains | unsure | Old `nightly-2026-07-07` (2.1 G) is a candidate if no `rust-toolchain` pin uses it. Check pins first. Others: `nightly-2026-07-20` 2.4 G, `nightly` 1.6 G, `1.94.0` 1.4 G, `stable` 443 M. |
| `~/.cargo/registry` | 1.1 G | cargo crate cache | unsure | Rebuildable, but needed by builds. |
| `~/.cargo/bin` | 104 M | installed tools | no | In use. |
| `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-1dOdZf` | 731 M | scratchpad of another session | unsure | Owner must confirm. |
| `/Users/ueli/Documents/semio/.cache/b/*`, ticket `🗑️generated` (see below) | | | | |
| `/Users/ueli/semio-wave-sp/1201`, `1203` | not measured | stage roots | see below | The full scan exceeded the time bound. Landed stage roots (below) total 42 M. |
| `~/.l`, `~/.l-H403`, `~/.l-H417.checkout`, `~/.l-R5`, `~/.ladybug`, `~/.local` | not measured | fleet dot-dirs | unsure | `du` on `~/.l` ran over 20 min (very high file count) and was stopped. Measure later with `du -d 1` per child and a longer budget. Live: `~/.l/3f08/boot-SR2` (bun process running). Live: `~/.l-H403/o/3f08/H419-policy` (`cp -cR` in progress). |
| `/Users/ueli/semio-wave-sp/1203/M1/ov` | not measured | overlay | no | Referenced by a running bun process. |
| ticket `🗑️generated` (all) | 1.4 G total | per ticket output | no, for now | Every ticket that owns one is `open` in `🎫️ticket.json`. None is closed, so none qualifies. Largest: `SPLIT-PLUGIN-WASM-...` (`🎆️26/🌙️11/☀️27`) 1.06 G, `FLEET-ONE-MACHINE-...` (`☀️13`) 273 M, `DEV-PROCESS-REACT-E2E` (`🎆️26/🌙️09/☀️15`) 259 M, `GET-PUZZLE-ARTIFACTS-...` (`☀️04`) 124 M, `FORMS-PLUGIN-END-TO-END` 62 M, `WORKERS-READY-WITH-LOW-RESOURCES` 57 M, `SHOOTING-PLUGIN-END-TO-END` 26 M, `FAIL-FAST-MOUNT-HARNESS-...` 16 M. Rule: delete `🗑️generated` only after ticket_close. |
| `FLEET-.../wave-1122-dist/🗑️generated` | 103 M | wave-1122-dist output | no, for now | Sub-folder of the open FLEET ticket. |
| `/Users/ueli/semio-wave-sp/*` landed stage roots (55 paths) | 42 M | stage roots of lanes with rc=0 in `train.log` | yes | Full list in `🗑️generated/DK1/landed-stage-roots.txt`. Landed per `train.log`. Small payoff. |
| `repo` `target` dirs at depth 4 or less | 0 | none found | n/a | `find -maxdepth 4 -name target` returned nothing. |

## Safe to delete now

1. `/Users/ueli/Library/Caches/semio/land/3f08bbea4d32/overlay/H85`
2. `/Users/ueli/Library/Caches/semio/land/3f08bbea4d32/overlay/H86`
3. `/Users/ueli/Library/Caches/semio/land/3f08bbea4d32/overlay/H87`
4. `/Users/ueli/Library/Caches/semio/land/3f08bbea4d32/overlay/H88`
5. `/Users/ueli/Library/Caches/semio/land/3f08bbea4d32/overlay/H89`
6. The 55 landed stage roots listed in `🗑️generated/DK1/landed-stage-roots.txt` (about 42 M). Examples: `/Users/ueli/semio-wave-sp/1203/SR2/stage`, `/Users/ueli/semio-wave-sp/1203/U3f/stage`, `/Users/ueli/semio-wave-sp/1201/H439/H430`.

Nothing else qualifies. No ticket `🗑️generated` folder is closed. The overlays are the only large item, and freed bytes may be below 44 G because of clones.

## Notes
- Scratchpad lanes in `spare-VO2sOR` (34 G) are the second big item. They need the owning session to confirm which lanes have landed before deletion.
- `~/.l*`, `wave-sp/1201` and `1203` remain unmeasured within the time bound. Re-run per child with `du -d 1`.
- Landed-lane detection uses `rc=0` on `END`/`DONE` lines in `🗑️generated/H403/train.log`. Queue ids in `🧰️scripts/H403/queue.txt` barely overlap with landed ids, so the queue file was not used for landed status.
