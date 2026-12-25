# 🤝️ Handover fleet-native, 2026-12-24 ~08:25 (hub g1-server)

Short names: `H=~/.local/share/semio/missing-half`, `C=~/.local/share/semio/contract-holds`.

## Processes

| what | now | start after a reboot | state | off |
|---|---|---|---|---|
| watcher (alarms only, writes nothing on live) | running, pid 61221 | `sh ~/.local/share/semio/missing-half/start-watch.sh` | `H/{state,alarms,acks,report}.json`, `H/watch.log`, `unconfirmed-alarms.md` | `kill $(cat H/watch.pid)` |
| contract hold + fleet-silence alarm (restores contract files on live) | running, pid 68568 | `sh ~/.local/share/semio/missing-half/start-hold.sh` | `C/base/`, `C/state.json`, `C/fleet.json`, `C/holds.jsonl`, `H/contracts.json`, `H/hold.log` | restore only: `touch C/OFF`; all: `kill $(cat H/hold.pid)` |
| placer | **stopped** | `sh ~/.local/share/semio/missing-half/start-placer.sh` | `H/auto.log`, `placed-half-sent-2026-12-23.md` | `kill $(cat H/auto.pid)` |

- Start the hold before the placer: the placer reads `C/fleet.json`.
- Rings go to `H/stops.log`. **Nobody is woken now**: read it first.
- While the placer is stopped, nothing watches root/framework loading or a blocked promotion.
- Watcher and placer call `repo` through `H/bin/repo`, which refuses while a contract fact differs (no automatic reinstall).
- Before a restart after contract files changed on purpose (no landing record): delete `H/contracts.json` and recreate it with `contracts.present()`.

## Open

- **Alarms:** 34 unconfirmed in `unconfirmed-alarms.md` (half-sent changes whose other half no machine had, or folders no machine published).
- **Held files:** none held by the placer. The 4 lowpoly files stay unplaced (coordinator). m07's unsent work is saved in `~/.local/share/semio/m07-unsent-2026-12-23/`.
- **Type check (08:19, worker, exit 1):** one error, `TiledMapHost/🖊️map-draw/🟦️.ts(56,11)` TS2339 `screen` missing on the event union; file placed by me from **g1-m07**. Log: `🗑️generated/native-typecheck-2026-12-24.log`. It covered the 75 placed TS files.
- **cargo check:** no result. Every attempt for trinity (rewriting, jack), lowpoly, gismap, gisterrain and framework was refused (no idle machine, promotion, no checkout, scheduler status unavailable). Script: scratchpad `checks.py` (lost on reboot); rerun `repo fleet run cargo check --on=any <workspace>`.
- **Locks (sha256/10):** root `7221b52778`, framework `64f2abcf11`, ✏️s `70777b1539`, hub `6ae7218665`. Root: my `34a7621284` (passed `--locked`) was overwritten by **g1-m16** at 06:04 with `7221b52778`; `--locked` not rechecked. ✏️s and hub stopped only at the offline download (`ar_archive_writer 0.5.5`, `aho-corasick 1.1.4`; coordinator's crates.io step).
- **Red crates:** `red-crates-per-worker-2026-12-24.md`.

## Notes waiting for authors (agent mesh not delivering)

- g1-m07: what is missing, is the gis work finished; the TS2339 above.
- g1-m21, g1-m17: unsupplied manifests (bim export energy and gltf from m21); puzzle 2d pdf serializer deleted but still named by the hub's puzzle composition (m21).
- Session "Fleet: change groups": my guard changes a copy it carries (`ringV1` keeps acknowledged alarms silent after restart; `blocked()` gained `reason`; new `unconfirmedReportV1`, `--alarm-file`).
- Contract-hold notes: none queued.

## Next step

1. Read `H/stops.log`, start the three processes.
2. Rerun the six cargo checks; fix or forward the TS2339.
3. Recheck all four workspaces with `--locked`; the coordinator runs the download step.
