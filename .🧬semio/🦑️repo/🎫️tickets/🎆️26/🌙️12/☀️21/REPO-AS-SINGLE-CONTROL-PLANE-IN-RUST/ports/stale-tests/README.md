# 🧓️ Three reds whose law is older than the code (test-only patches, NOT RUN YET)

Cut while the install runs; nothing here was executed.

- `1-pressure-mebibytes` (🌡️pressure, 3 red): the reader goes through the capacity gate's `reduceHostSampleV1`, which answers whole MiB; the law demanded page precision. All three differences are exactly that floor (e.g. 7122731008 → 7121928192).
- `2-journal-sealed-home` (📍️directory, 1 red): the test preload seals `os.userInfo().homedir`; the product reads it, the law compared with the password database. The later child-process lines of that test are not yet verified.
- `3-slot-booking-before-slot` (🪑️slot, 1 red): book first, then the slot (decided as wanted). The law is now two laws: a load waiting for the gate leaves `active` 0 and a smaller load gets through; a booking that finds no slot is released at once and asked again only when a slot frees. `🟨️.mjs` does that at the second `fits()` check (`reservation?.release(); continue` → `waitForWorker`).

`sh apply.sh` checks, `sh apply.sh --apply` writes.
