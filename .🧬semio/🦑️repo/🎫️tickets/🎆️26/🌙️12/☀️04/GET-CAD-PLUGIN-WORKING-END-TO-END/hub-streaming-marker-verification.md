# Streaming Marker Verification

The final output suite passed 3/3 tests and 27 assertions against snapshot `9c42cf684991`, including more than 1 MiB on each stream, retained byte and line bounds, an oversized nonmarker line, exact counts zero through three checked with SQLite, split markers and split UTF-8 bytes from an owned Node child. The completion corpus passed 2/2 tests. The final authenticated Hub run remains separate from these focused checks.

The changed files are `🌎️hub/🧪️testing/🎛️run/🟦️.ts`, `🌎️hub/🧪️testing/🎛️run/🧾️completion/🟦️.ts`, `🌎️hub/🧪️testing/🎛️run/🧾️completion/🧪️tests/🟦️.ts`, `🌎️hub/🧪️testing/🎛️run/🧾️output/🟦️.ts`, and `🌎️hub/🧪️testing/🎛️run/🧾️output/🧪️tests/🟦️.test.ts`.
