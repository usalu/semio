# ZIP Directory Bounds and XLSX Source Coverage

ZIP64 inspection now checks that the locator offset fits the host address space and that the record's fixed header and declared payload fit before the locator. The shared directory reader also checks that the central directory ends before the end record and that its byte extent can hold the declared number of fixed headers. Central header inspection uses the same directory bounds.

The tracked neutral fixture covers a valid ZIP64 archive and six refusals. The repository code, compiled in a focused native harness, originally accepted a record placed in the EOCD comment and a record with an undersized declared payload. The current reader and header inspector pass all seven cases. Python's standard-library `zipfile` confirmed the valid archive, and independent `struct` geometry verified the neutral fixture. The bounded long-comment scan still passes its prior Python comparison, and `repo limits` passed. The full managed ZIP integration test remains pending.

The XLSX browser publication gate previously omitted ZIP source drift. It now compares the recorded ZIP Rust sources against the live tree and requires the ZIP reader, byte primitives, encoder, and XLSX controlled importer. The provenance audit failed on the old check and passed after the repair, including changed ZIP content and omission of the loader from the signed source inventory. The current prototype receipt covers 90 ZIP Rust files. It detects the change to the directory reader and refuses to certify that bundle against current code.

## Exact classic entry count boundary

Python zipfile wrote classic archives at 65,534 and 65,535 entries and switched to ZIP64 at 65,536. The previous Semio reader treated a 65,535 count as unconditionally requiring a ZIP64 locator, even when both classic size fields were present. It now uses the classic value if the locator is absent. A locator signature inside the declared classic central directory does not indicate ZIP64. A sentinel size or offset still requires a locator and complete ZIP64 record.

The neutral fixture records all three counts and a classic archive whose last entry comment contains locator-shaped bytes. The independent Python check passed all four cases. For the embedded signature case Python's reader also mistook the comment for a locator, so the oracle independently verified the original central-directory extent and read a copy with one comment byte changed. The Semio native harness receives the exact original bytes. The existing managed mounted test uses a seal that predates this fix.

The registered ZIP codec test covers all four paths. The actual-source Rust harness later compiled and passed all four cases. For each archive it checked both the directory count and the number of inspected headers against the neutral fixture and the independent writer. This verifies the actual reader and inspector in a focused native binary. The registered full ZIP codec suite still needs a verdict.

Wire format reference is [PKWARE APPNOTE sections 4.3.14–4.4.24](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT).

The baseline-only compile was cancelled after 166 seconds waiting on a 3,584 MB reservation. No compilation or baseline verdict occurred in that attempt.

The file-first dry run resolved this source to `semio-s-artifact-stdio-zip-opc`, target `zip_codec`, through the native Cargo runner. The fleet attempt exited 2 before dispatch. Its reported reason was `no worker could take the operation: Incomplete fleet observation`.

The focused limits check passed for both Rust files. The fallback actual-source harness is now live under an explicit 256 MB outer reservation and was still waiting for that reservation at the last poll. Mounted XLSX remains live on its separate earlier seal.

A targeted attempt on g1-m02 also exited 2 before dispatch. The worker view reported about 7,483 MB available with no memory hold at selection time. The dispatcher returned `no worker could take the operation: Incomplete fleet observation`.
