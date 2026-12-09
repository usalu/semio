# Checkout snapshot streaming memory

Measured 2026-12-09 on the local macOS fleet host against the verified c04 BIM source cut. Its canonical manifest is 45,104,135 bytes with 181,149 records, including 180,830 files and 319 links.

| Operation | Buffered | Streamed |
| --- | ---: | ---: |
| Hash-only transient RSS increase | 45,481,984 bytes | 15,777,792 bytes |
| Isolated table reader peak RSS | 459,423,744 bytes | 247,119,872 bytes |
| Isolated table reader elapsed time, one sample | 277 ms | 340 ms |

The table reader peak fell by about 202 MiB. The hash-only measurement fell by about 28 MiB. The table reader samples capture the RSS tradeoff and do not establish an elapsed-time trend. The already-running playground was not restarted. These numbers measure the reader process rather than accumulated service footprint or reclaimed system memory.

The verified root streams SHA-256 over manifest bytes before trust. A valid exact root was accepted and an altered manifest with a copied receipt and the same short ID was refused (run `20261209T193042071Z-10956-pfer2t`). An independent Python SHA-256 implementation derived the same digest on the real cut (run `20261209T193051887Z-11123-hut9d7`). The canonical table and file/link maps stream UTF-8 directly into their output representations. The stricter immutable-reader path keeps its identity-checked file descriptor handling and shares the row validator.

Three targeted fixture tests passed with 58 assertions in `20261209T193656676Z-17134-i3c757`. The neutral streamed-row fixture covers a four-byte character split across the read boundary, duplicates, missing final LF, invalid UTF-8 and a leading BOM. Canonical ordering covers combining forms and BMP and supplementary characters. The existing independent Python fixture oracle derives the same canonical manifest digest. Real table measurements are preserved in runs `20261209T193213637Z-12664-d0tpyt` and `20261209T193350249Z-14134-zstlz2`.

The operational gate for House remains the separately managed 3 GiB browser reservation. Measured parser savings apply to subsequent runs without changing that reservation or the macOS free-memory floor.

## Broader regression pass

The initial broader run `20261209T193917485Z-20446-5gcrua` surfaced an unrelated retirement test assumption that a chosen cache path must directly contain the checkout base. On macOS with the managed overlay volume mounted, the selected base lives on that volume, and the chosen cache path participates in its identity. The retirement test now checks the behavior it owns: removing an unheld retired generation, retaining a held one, and resolving a distinct current base with the protocol directory name. Existing path-policy fixtures separately cover location selection.

The follow-up selected 27 snapshot tests and passed all 333 assertions in `20261209T194029610Z-22202-fhwv9s`. Ten other cases were outside the selected run. The acceptance runner and gbXML guard passed 29 tests and 91 assertions in `20261209T193936593Z-21013-d87xt9`. The current local publication receipt independently returned HTTP 200 and contained the expected exact component digest in `20261209T194038975Z-22389-bi4tru`. At that check House remained in the original queue, 1,913 MB short of its 3,072 MB request. The browser was not started.

The selected streamed-row test now also sends the exact generated fixture bytes to an independent Python UTF-8/regular-expression reader. The oracle checked the 656 accepted rows and matching Unicode pathname digest, then rejected the same four malformed variants. All 18 focused assertions passed in `20261209T194136090Z-23525-pv2rjy`.

## Streaming the capture writer

The capture previously materialized the entire canonical manifest before hashing and again handed that complete string to the file writer. It now writes at most one serialized row batch at a time to the private capture stage and updates SHA-256 from the same bytes. It awaits each file write and checks cancellation before the next batch; normal stage retirement removes incomplete output. Fast reuse routes still bypass this write. A recapture that later finds an equivalent existing generation creates a temporary manifest in its already-private stage before discovering the matching digest. That file is retired with the stage.

The isolated real-c04 encoding comparison went from peak RSS 446,592 KiB with whole-text encoding to 319,072 KiB writing and hashing each buffer from a single open file handle, about 125 MiB lower. Both reported 248 ms for the measured write/hash segment in their respective samples. These runs `20261209T195524456Z-39397-j4s06g` and `20261209T195730115Z-41464-faqnhg` used an already loaded real 181,149-row table. They isolate encoding and writing with the same operations as the production change and do not measure full recapture or release memory from the current host process. A stream-pipeline trial peaked at 425,536 KiB, so the chosen implementation awaits bounded file-handle writes explicitly. Independent Python SHA-256 confirmed four trial files match the same 45,104,135-byte existing manifest in `20261209T195815698Z-42182-45xqil` and removed the temporary outputs afterward.

The new neutral fixture encodes 8,193 files and one Unicode link across three batches. It failed before implementation, then passed as part of 28 selected snapshot tests with 342 assertions `20261209T195815719Z-42181-rtrp7x`. Existing production capture tests verify canonical ordering, digest/receipt agreement with an independent Python implementation, and cleanup on cancelled capture. Ten other cases were outside the selected run.

## Streaming identity-checked verification

Warm reuse and full verification now decode and hash canonical rows incrementally. The immutable path still opens a regular single-link file with the same no-follow and nonblocking flags, reads at most its validated length through its held descriptor, and checks the descriptor and path identities before trusting the data. The final verification still refuses a ledger replaced with byte-identical contents during the walk. Warm live-row serialization hashes each sorted encoded row without building a second manifest string.

The controlled metadata-only benchmark copied the real 45,104,135-byte c04 ledger and receipt into a sandbox that intentionally contained none of the model files. The held buffered implementation and current streamed implementation returned the same c04 digest, the same count of 181,149 absent paths, and an expected negative verification verdict. Peak RSS fell from 367,456 KiB to 267,328 KiB (about 98 MiB). These are isolated samples of metadata parsing and missing-path reporting, not a full tree verification time or a reduction in the current playground process. The comparison took 408 ms and 421 ms respectively (runs `20261209T200948793Z-59255-he1mdt` and `20261209T200948078Z-59243-taaqtq`). Both cleaned their own scratch copies. The fixed identity test, warm reuse, retirement overlap, cancellation and Python-derived canonical digest passed in the selected regression runs.

## Broader cross-platform test pass

The first expanded light run exposed that the long-root test assumed an explicit cache folder would always be the physical destination. The marked macOS overlay volume intentionally chooses a short root and uses that setting only in its identity. The test now simulates the supported no-overlay path through the existing volume probe while exercising the actual capture refusal in English and German. The same-volume clone test uses that fixture isolation so source and target genuinely share the clone-capable device, creates its 256 MiB fixture in 1 MiB writes, and checks file length by metadata rather than reading a second 256 MiB buffer. Both targeted tests passed. The full selected checkout run `20261209T201343754Z-64185-a87b5g` passed 38 tests and 407 assertions. The only excluded case starts its own Cargo compilation.

The retained browser publication was also checked independently at 41 files and 219,179,417 bytes against existing receipt readers. The full completion reader rejected a forged cut capability as designed. This preserves the open requirement for a real cut-authorized replay without retaining preparation. [Cut completion evidence](c04-completion-read-probe.md)
