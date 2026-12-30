# Preview stylesheet source scan diagnostic

The installed `f3b4a7a9934e0337` response trace records a 450,479-byte stylesheet, a 759,289-byte script and a 15,364-byte font. Play globals import the renderer stylesheet. The renderer adds source scans for the engine, canvas and world and one authored cursor rule. The shared UI theme and the Play source scan remain in both isolated cases.

Running Tailwind’s installed compiler and scanner against the current source, scoped to the site’s Vite root, scanned 9,088 files and generated 321,325 optimized CSS bytes, or 50,339 bytes with local gzip. Omitting the renderer scan directives while preserving its authored cursor rule and imports scanned 3,700 files and generated 296,713 optimized CSS bytes, or 46,382 bytes with local gzip. The diagnostic savings were 24,612 raw bytes and 3,957 gzip bytes (`20261228T150701025Z-74395-qygrwt`). The compiler output differs from the canonical Vite artifact, so neither the byte difference nor the scan counts establish a deployed saving.

The source is `preview-css-source-diagnostic.mjs`. No stylesheet or producer configuration changed. The measured candidate warrants packaged equivalence evidence before any removal of shared selectors. The current delivery priority is exact native editor availability and browser acceptance.
