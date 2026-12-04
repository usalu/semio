ready to land: /Users/ueli/semio-wave-sp/1203/FS1/stage (queued `FS1 <stage> TR`; stage-restricted typecheck did NOT run: waited 849 s for 4 GB, killed by recorded pid)

# FS1: overlays on a repo-owned no-journal, no-Spotlight volume
- NEW `overlay/💽️volume` (policy + schema en/de, tests, Python oracle): macOS creates once one sparse ASIF APFS image `~/.lv.asif`, attached `--nobrowse` at `~/.lv` with `.fseventsd/no_log`, `.metadata_never_index`, identity file, written before the last mount; no privileges, no launchctl, no mdutil. Linux/Windows: no-op (policy `platforms`). Off switch `SEMIO_LAND_OVERLAY_VOLUME=off`; failure = one bilingual notice, overlays stay on the boot volume.
- `landOverlayBaseV1` (land/🟦️.ts) returns `~/.lv/o/<4hex>` (also for SEMIO_LAND_CACHE callers, keyed by chosen dir) only for the real home; every caller (train, boots, stage runs) is covered with zero touch.
- `landBuildOverlayV1` clones from a same-volume mirror (`~/.lv/m-<hex>`, kept up to date incrementally, lock folder per mirror) because clonefile cannot cross volumes (a plain copy would be 12 GB per overlay).
- Tests 10/10 in an overlay (python oracles: plan table, command sequence, markers, tree digest, base name, real mount placement incl. nobrowse/apfs/other device/mdutil disabled); mutation (markers skipped) = 3 red.
## Measurements (load 30-65, noisy)
- Unmarked image: 128k-file copy wrote 14 journal pages (+1 GB fseventsd RSS); with no_log 0 pages, RSS flat. Real `~/.lv`: 3 full overlay builds + removals (~1M fs ops) left `.fseventsd` with only `no_log`.
- Build: before (clone on boot volume) 172 s, removal 152 s. After: cold incl. mirror seed 1055 s (once), steady 427 s and 664 s (load 45-65), removal 95-237 s. NOT faster under this load (mirror refresh walk + clone); gain is the zero journal/Spotlight churn. fseventsd CPU/RSS deltas are unattributable while every other lane still churns the boot volume (RSS 3-7.5 GB meanwhile).
## Notes
- Existing `~/.l-H403/o/3f08/*` and TR seeding (`mv ~/.l-H403/o/3f08/U3 .../warm-0`) refer to the old location; after landing, overlays live at `~/.lv/o/<hex>`; lane cleanup paths change likewise. Disk sweep covers only `~/.l`.
- `~/.lv` (mounted, 12 GB mirror) left in place on purpose so the first landing skips the 17 min seed. Windows equivalent unproven.
