# Progressive texture fallback

The native mesh appearance rejected a missing preferred image before considering its declared fallback. When a core PNG arrived before an optional WebP, the progressive preview showed an unowned-texture fault despite having usable pixels. The new neutral fixture reproduces that arrival order and compares decoded pixels with sharp; it failed before the change in run 20270101T053139471Z-30752-8h214l.

The appearance selects the available fallback when the preferred record is absent, preserving the slot's UV set, transform and sampler. When the preferred image arrives, its identity changes the existing image signature, so the appearance can rebuild with the preferred texture while reusing geometry. Preferred decode failure still retries the available fallback, and retirement still prevents late retries.

The new test and existing extension-texture and material-fault suites passed 11 tests in run 20270101T053232764Z-81555-7ycvwf. This verifies texture data and selection, not rendered GPU pixels. No Rust or heavyweight build was changed or run.
