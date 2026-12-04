# Graph Closure Publication Memory

## Live Graph Ownership and Evidence

The full-checkout resident worker repeatedly reported `build:closure-graph`, `build:command-source-imports`, `build:command-source-packages`, and `build:selected-source-inputs`. A sampled heap census held 24,341,300 objects, including 12,069,551 strings and 2,832,726 arrays. Bun attributed 3,405 MB to managed heap and 2,106 MB to external memory. The owner log also recorded an inference that reached 97,839 prior rows and could not obtain the authored 4,096 MB child allocation. These are aggregate measurements across the graph phases. They establish pressure from retained data and transient processing, and they do not assign the whole worker footprint to closure publication.

The selected source closure publisher packed every missing observation layer in one `Promise.all` and assembled a second full JSON text for the record. The existing durable store can have hundreds of layers per closure recipe. The isolated production save fixture exposed the added memory by publishing a 108,000-row entry with 24 distinct layers. A test sink sampled RSS at each native compression write.

## Bounded Publication

The existing closure store writer emits canonical JSON rows into at most 64 KiB of UTF-8 per chunk through the runtime's native Brotli codec. It streams a large layer or entry to a private, exclusive temporary file before renaming it. Small records still use a bounded single-call encoding. It writes one layer at a time for an entry, and identical layer digests retain the same references in the final entry while requiring a single durable write. The row list is hashed incrementally from the same canonical text. The existing decompressed-byte digest, layer ordering, value digest, entry identifiers and store ownership stay intact.

The graph source inference passes the original owner's cancellation signal to the publisher. A cancelled write retires its temporary leaf. The entry is installed after its required layers and value. The existing low-space collector can retry the same canonical generation once.

| Owned 108,000-row measurement | Before save | Peak RSS | Save time |
| --- | ---: | ---: | ---: |
| Baseline, observed full-buffer writes | 198 MB | 400 MB | 220 ms |
| Revised serialized full-buffer test sink | 200 MB | 364 MB | 288 ms |
| Revised production native stream | 200 MB | 315 MB | 410 ms |

The revised stream reduced the measured publication increase from 202 MB to 115 MB on this fixture. The observed sink went from 24 pending writes and 4.24 MB of compressed buffers to one pending write and 0.177 MB. Both implementations returned `8f14a40a9aa4c26733312cf97042b1747af9256fa0cdd8b9221e5282c2fcc785`. The process measurements include the fixture's already materialized rows and a common Bun implementation, and were collected on macOS. This optimization reduces publication transients. Whole-checkout graph completion remains blocked by insufficient live host capacity.

## Verification

The test-first regressions reproduced simultaneous duplicate writes and successful publication after a requested cancellation. The revised tests check the decompressed bytes against the exact Node crypto and JSON oracle, verify serialization of duplicate layers, and prove that cancellation leaves no visible entry or temporary file. Existing fixtures exercised canonical cross-machine bundle ordering against Python, low-space retry and retention, and reading the persisted format.

The final closure suite passed 16 tests and 387 assertions. In a combined test run alongside profiling, the existing collector's memory assertion sampled 114 MiB against its 110 MiB limit. It passed in isolation and again in the complete closure suite run without concurrent profiling. The collector still uses batched full-record decoding and is independent of the revised writer.
