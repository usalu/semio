# Early WebP export size refusal

Draw's WebP export checked its download byte limit only after the encoder had finished writing and retiring the entire file. On the shared 256×256 noisy fixture with a 4096-byte limit, the previous path buffered a 196688-byte file before refusing (`20270101T113851524Z-4894-atjzxq`). This wasted browser work and memory on an export already known to exceed the limit.

The shared WebP encoder now exposes only the length of its private buffered bytes. Both Draw raster codecs check that count after each bounded encoding advance and refuse as soon as it exceeds the limit, without publishing any partial file. An individual encoder advance may still exceed the limit by its bounded work quantum; this is not a byte-exact memory cap. The accepted version of the same fixture decodes pixel-for-pixel using Sharp.

The targeted TypeScript test passed (`20270101T113917228Z-7733-uelugi`); the complete Draw raster codec suite passed 5 tests (`20270101T113945909Z-10705-1vzahl`), and the shared WebP encoder suite passed 6 (`20270101T113945909Z-10704-y5vnri`). A matching Rust test uses the same fixture but was not compiled or run because native build admission is constrained. Scoped limits found no near or over rows.
