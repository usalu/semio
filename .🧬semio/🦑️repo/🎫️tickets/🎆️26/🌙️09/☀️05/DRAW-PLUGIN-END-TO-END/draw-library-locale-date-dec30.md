# Document library locale formatting

The shell's locale resolver explicitly accepts underscore-form tags such as en_GB and de_CH, but the library passed the unmodified value to Intl.DateTimeFormat. Both mounted real-memory-store cases threw RangeError before rendering the library.

The library normalizes underscores to hyphens when constructing its date formatter, preserving the selected language and region. The language-neutral fixture covers English and German underscore tags plus a standard hyphen tag; the tests check localized headings, formatted stored dates, and the underlying timestamp against SQLite.

Validation: the full mounted library and adjacent suites passed 95/95 across seven files. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-copy-name-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket. This is mounted jsdom and in-memory storage, not a live-device test.
