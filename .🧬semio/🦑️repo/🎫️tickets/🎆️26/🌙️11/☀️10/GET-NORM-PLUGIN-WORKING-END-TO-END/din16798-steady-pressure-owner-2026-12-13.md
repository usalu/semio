# DIN EN 16798 steady-pressure owner

`steadyPressure` is an optional atomic document owner with a typed `SteadyPressurePathKind` and ordered path records. It remains independent of the envelope-pressure test and site-wind records, including independent clear operations. Snapshot, aggregate, diff and mutation schema mirrors, native and TypeScript codecs, text/binary mutation tag 66 and the `steadyPressure` edit resolver carry the model. The SQLite parent and ordered path tables retain exact IEEE words.

The full independent AJV/SQLite/TypeScript suite passed 36 tests and 209 assertions (`20261213T050803332Z-13711-c56msn`), including all three ordered path kinds and set/clear wire cases. The native source parsed through rustfmt (`20261213T050818253Z-13918-osboxz`). Native type-check and named mutation, SQLite, text and binary laws remain pending the coordinated framework build; no native execution is claimed.

The existing 153 snapshot and 72 sparse diff fixture before-images are retained as `din16798-steady-fixture-preimages.json` and `din16798-steady-diff-preimages.json`.
