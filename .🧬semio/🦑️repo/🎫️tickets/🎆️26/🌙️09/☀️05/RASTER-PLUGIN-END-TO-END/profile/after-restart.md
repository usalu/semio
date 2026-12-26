# If /private/tmp is gone

- Everything of the raster content session worth keeping is here (`*.patch`, reports, `profile/`) and, for loose scratch files, in `~/raster-content-scratch-2026-12-25/`.
- `load-law.py` needs raster-build's `content-check.py` (copy: `session-scripts/content-check-of-raster-build.py`) **and its libraries** (`/private/tmp/p6/diagnose-x/out12` with `sources.json`). The libraries are not saved: after a restart a component build must produce them again, then point the script's `CHECK` and the copy's `LIBS` there.
- The private tree `/private/tmp/c1` is a clone of the build tree plus patches from this folder; recreate it, do not restore it.
