# Check result windows

The manifest schema defines a result window by an exact unsigned 64-bit start ordinal and an unsigned 32-bit row limit. Native and browser consumers can seek to the first intersecting segment by binary search and advance only through the requested segment intersections. Each slice retains the source segment, output start, translated source offset and bounded count. Neither reader allocates based on the total result count or walks unrelated source positions.

The same language-neutral fixture covers an empty result, single and mixed sources, zero limits, a nonzero source offset, a request past the end, and ordinals above JavaScript's safe integer boundary. SQLite computes interval intersections independently and Ajv checks the request schema. The red JavaScript receipt is `20261227T031443225Z-65182-o2la25`. The current manifest suite passed 6 tests and 1,161 assertions in `20261227T031524723Z-66703-m4noj9`. The isolated production Rust implementation passed the same nine windows and a 50,000-segment tail seek in `20261227T031557730Z-67757-j5aev7`. The native package also contains a mounted fixture test; its full workspace execution is pending.

Slices identify the source positions the Checks window needs. The live window still requires authenticated page delivery, receipt-backed result publication and bounded UI application.

## Literal source windows

The native ACD1 reader retains text only for requested records while validating the earlier header and record framing. It validates complete UTF-8 fragments in bulk and carries up to three bytes across chunk boundaries. A consumer can stop at the exact requested record boundary, or continue through the remaining suffix to verify the whole source. Independent DataView checks derive prefix lengths from the shared bytes. The two JavaScript suites passed 8 tests and 1,184 assertions in `20261227T031822025Z-72959-rp02ih`. Isolated production Rust in `20261227T032054489Z-78935-cjlxan` passed 15 chunk/window combinations, refused malformed skipped UTF-8, and processed a 2 MiB skipped field with bounded text capacity.
