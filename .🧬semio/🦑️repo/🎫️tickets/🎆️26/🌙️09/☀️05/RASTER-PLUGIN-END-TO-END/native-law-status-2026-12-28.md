# Native law verification status, 28 December 2026

The prior `law.log`, `panels.log`, and `documents-2.log` ended during compilation and contain no test verdict. The earlier `documents.log` reports 10 of 17 passing before subsequent source changes; it is not evidence of the current source behavior. The handover reports 21 of 25 panel laws passing before test-side fixes, with no completed rerun.

`raster-tests.sh` temporarily removes `lopdf` from the format-bridges Cargo manifest and replaces the Raster lockfile, restoring both on exit. Its `frozen-check.sh` uses the pinned nightly and the compiler image `~/.l/raster/o/3f08/x/p-3e0745ab/m`, with native build directories `check/t` and `check/b`. It therefore cannot safely overlap a snapshot of `check`.

At the current capacity sample, available memory was 4432 MB, floor 3276 MB, headroom -968 MB, with 12 running grants and 5 waiting. Native compilation must await admission and must not compete with the release build. The correct verification remains a fresh run against the current source, including editor panels, document laws, large-document reopening, cancellation, stale frontier, pixels, merge and flatten.
