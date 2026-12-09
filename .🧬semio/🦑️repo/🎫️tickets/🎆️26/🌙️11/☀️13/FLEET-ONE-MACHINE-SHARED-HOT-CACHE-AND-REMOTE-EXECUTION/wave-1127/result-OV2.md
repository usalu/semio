# OV2 (12/07): overlays on a silent volume, fseventsd relief

ready to land: OV2a (stage /Users/ueli/semio-wave-sp/1207/OV2/a, queued after UC1b, dep UC1b).

## Findings
- `.fseventsd/no_log` is per volume, not per directory. Measured with an FSEvents history replay (probe /Users/ueli/semio-wave-sp/1207/OV2/probe/fsev.swift): 400 files in a folder carrying its own `.fseventsd/no_log` replayed 401 events, the control folder 401. On the silent volume `~/.lv`: 1 event (history-done only). Option (a) is refuted.
- One cold overlay of `🧰️framework` (58k files), loaded host:
  | step | root volume (today) | silent volume, clone from in-volume master |
  |---|---|---|
  | cp -cR clone | 30.7 s | 17.0 s |
  | rm -rf | 12.7 s | 10.5 s |
  | file events (clone+rm) | 42,861 | 1 |
  | one-time seed of master (cp, cross volume) | - | 62 s |
- A walking refresh of an unchanged master costs 109 s (JS) and rsync >120 s on this loaded host, more than the clone saves. So the master follows live by the change journal (`stagePlanSyncV1` + `stageSyncRowsV1`, own cursor per mirror); a walk only when the journal cannot vouch.

## Design (OV2a)
- New `🚉️land/🪟️overlay/🧊️volume/`: `🟦️.ts` (pure plan table, observation, read-only `landOverlayVolumeMountV1`), `🛠️provision` (`ensureLandOverlayVolumeV1`, first-use creation via `ensureCasVolumeV1` seeded image with no_log + never_index, identity marker `.semio-overlay-volume`), `🪞️master` (lock, mirror refresh, `landOverlayCloneV1`).
- `landOverlayBaseV1`: variable of the policy > mounted+ours+silent `~/.lv` (`~/.lv/o/<hash>`) > same-device `~/.l`. `landBuildOverlayV1` default clone = master clone when the overlay is on the volume. `withStageOverlayV1` ensures the volume (skipped when `overlayBase` or the variable is set; failure is reported and falls back).
- Recovery: unmounted + image present: existing `~/.lv.asif` or `~/.lv.dmg` is attached first; a new `.dmg` is created only when no image exists or the attach fails (a failed own `.dmg` is removed, a failed `.asif` left alone). Linux/Windows: no-op.

## Proof
- Red (live): `landOverlayBaseV1` ignores an offered volume (`/.l/6588`), volume module absent.
- Green: `repo stage test OV2/a` volume tests 11/11 (96-row plan table vs Python oracle, base choice, create/reattach/recreate with fake runner, asif reattach + attach-failure fallback, journal-driven master with Python tree digests, real macOS 256 MiB volume create/detach/reattach/delete-recreate), land tests file 78/78 (earlier run, same implementation).

## For the coordinator: train switch (do not edit by hand before OV2a lands)
In `land-batch2.sh` (and land1b.sh) change the one line setting the variable:
`SEMIO_LAND_CACHE=$HOME/.l-H403` -> `SEMIO_LAND_CACHE=$HOME/.lv`
(base becomes `~/.lv/o/<hash>`; with the variable set the volume is not auto-provisioned, so run one `repo stage test` first after a reboot, or leave the variable unset and the base chooses the volume itself.) Existing overlays under `~/.l`, `~/.l-H403`, `~/.lv/o` were not touched.

## Queue and WM1b
- OV2a is at queue line 1 (coordinator removed the UC1b dependency). The precheck flag `chain-conflict:land@WM1b` belongs to WM1b, which sits at line 86, after OV2a.
- WM1b (owner RS75) needs a full restage onto live: its bases are stale on about 11 files; a 3-way merge onto live conflicts in `land/🟦️.ts` (imports `waitV1`, `openWriteWindowV1` that live no longer has), `stage-run/📖️texts`, land tests, `🧭️flow`, `🧺️batch` (also chain conflicts with LB1e and TR1a2). I tried, backed up the original at `/Users/ueli/semio-wave-sp/1207/OV2/bak-WM1b`, and restored it unchanged.
