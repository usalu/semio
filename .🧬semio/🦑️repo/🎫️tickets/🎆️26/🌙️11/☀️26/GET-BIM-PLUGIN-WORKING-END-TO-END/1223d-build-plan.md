# 1223d component build: fit and time estimate (23 Dec, about 10:45)

Start only after the native check, on the coordinator's word:
`sh playground-cycle.sh prepare-1223d /Users/ueli/.l/3f08/c/f2b82607ee75`, then `component <new root> 1223d`.

## Overlay (`make-1223d.py`, patch list `1223d-patches.txt`)
Built fresh from `~/.frz/bim` on each run. Now: 86 files (29 BIM, 57 framework, 5 merged onto the base), no conflict.
- Dry run on f2b82607ee75 (`patch -F0`): all listed patches apply except one hunk of `0d` (input-funnel, TypeScript) and, because `0d` is then missing, one test hunk of `0e`. Both merge cleanly with diff3, which is what the script does.
- `hole-bridge`, `scene-room` (both files) and the crash fix apply exactly and are in `~/.frz/bim`.
- `hole-exact`, `history-id-check`, `outlines-first` are NOT in `~/.frz/bim`; listed, reported as left out. Once applied there they are picked up.
- A new framework patch must be added to `1223d-patches.txt`; BIM plugin files are found by comparison.
- Not checked: that the republished locks take the new `tool-run` dependency of the plugin window crate (`prepare` stops if not). Nothing compiled.

## Units and time
Estimate from the units of run 123 and the `Cargo.toml` graph (an upper bound: features are ignored): about 970 of 1182 units, 850 crates, all 260 BIM crates. Cause: value clone, manifest, ui runtime/layout, geometry and plugin sit low, and non-check builds have no early cutoff.
Without more fleet use: admission 5 min, compile 100 to 140 min (7 to 10 units a minute, memory bound here), link and stage about 22 min. Total about 2.5 h (2 to 3).

## Fleet
`snapshot-build.sh` sets `SEMIO_OFFLOAD_FLEET_SLOTS=0`: single units still went to workers, but Cargo stays narrow. 18 workers reported 93 idle slots at 09:49. A width of about 24 (`SEMIO_OFFLOAD_FLEET_SLOTS`, about 112 MB per job here) lets independent units run side by side; the longest dependency chain is 167 units. Guess: about 1 h in total. Unmeasured with this tooling; the link went to a worker once with `queue-timeout`, and a remote compile of the two units with unstable crate hashes can give other bytes (harmless now that entries hit).
