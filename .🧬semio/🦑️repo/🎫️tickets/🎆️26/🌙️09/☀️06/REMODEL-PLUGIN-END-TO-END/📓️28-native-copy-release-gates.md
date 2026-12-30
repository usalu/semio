# Native Copy evidence in the release gates

The previous large Copy gate only compared two browser catalogue strings. A duplicate
entry can contain the same native root. The release journey now downloads and reads
the original, copy and retained original archives. The evidence validator requires two
distinct native roots and the original's unchanged root alongside the existing
catalogue and reconstruction checks.

The reader uses the canonical archive decoder and the existing SPR CRC32C function.
It validates portable, browser and raw canonical extents, checks every SPR frame and
requires one unambiguous Remodel document record. The test corpus includes encoded
dictionary and prefixed UUID identities, damaged checksums and back lengths,
truncation, repeated records, mismatched schemas and unsupported compressed identity
records. It checks the narrow identity framing used by the UI and is not a full native
history semantic validator. It independently read the retained 8,764,644-byte
production-format AP1 file as `01a2b310-452e-7d93-9354-45c1c7abde6d`.

The new ordinary Duplicate browser step uses the actual Documents list, checks the
native roots in downloaded browser files and reloads the duplicate with all three
photos. It exercises the browser-download fallback in its own browser context.
The 33 actual Bun tests cover the witness, authored evidence and isolated Pages handoff.
Four root decisions were also evaluated against SQLite. The real authored application
journeys remain pending the current verified bundle and native producer.
