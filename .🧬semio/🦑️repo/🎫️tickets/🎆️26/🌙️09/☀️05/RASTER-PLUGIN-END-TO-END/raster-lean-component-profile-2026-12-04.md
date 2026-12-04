# Raster Lean Component Profile

The thin-LTO prototype component final was predicted at 9,744 MB, and with measured noncompiler overhead required 10,639 MB against the 10,240 MB host ceiling. The completed dependency units remained held but the final could not be admitted.

Added `semio-hub-raster-component` to the existing prototype lean composition policy. The authored Cargo profile renderer selects `--profile prototype` with `--config profile.prototype.lto="off"`; it retains `opt-level=s`, 16 codegen units, debug 0, and no incremental compilation. This is the existing prototype profile with an admitted configuration override, not another profile or release behavior. A profile identity change may invalidate previous units, so cache reuse is not assumed. Release Raster remains thin.

The language-neutral Raster prototype/release policy cases failed before the change and passed after it. The complete profile test suite passed 19 tests and 976 assertions, including SQLite selection checks and consumed-view/profile identity checks. The canonical lean component build and publication are separately running; their actual final arguments, completion and browser receipt are not claimed here.
