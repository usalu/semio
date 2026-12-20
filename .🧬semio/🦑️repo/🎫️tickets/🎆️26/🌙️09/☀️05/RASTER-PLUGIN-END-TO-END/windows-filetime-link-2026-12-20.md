# Windows FILETIME linkage recovery

The host-capacity native-memory importer required `windowsFileTimeUnixMillisecondsV1`, but the Windows process ancestry native owner did not export it. The owner already defined the FILETIME epoch and supported range and used the same conversion for process creation time. The owner now exports the conversion and its process-start reader shares it, retaining its existing rejection of zero milliseconds. No lease, admission, or Windows native execution semantics were bypassed.

Changed files:

- `🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🪟️native/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🪟️native/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🪟️native/🧪️tests/filetime-milliseconds.json`

The neutral fixture covers epoch and sub-millisecond boundaries, the maximum supported second and its successor, and unsigned 64-bit extremes. The test compares those cases with Python datetime as an independent oracle. The full native ancestry suite passed 8 tests, with one Windows-only test skipped on macOS, in run `20261220T165232365Z-33971-cogkt7`. Direct imports of both the owner and the native-memory consumer passed in run `20261220T165146722Z-33087-gabgz8`. After repair, authenticated peer g1-m07 supplied an integrity-verified copy containing the export in run `20261220T165320805Z-34772-enohx7`; the earlier peer request was blocked by the same live linkage error. This validates linking and portable conversion on macOS, not Windows kernel execution.
