# Tool trace palette linkage

The authored Canvas2d tool-run trace imports `resolveToolRunTracePalette` and `ToolRunTracePalette` from the shared trace owner; the current shared module had neither export. Its existing verdict and highlight tokens are the source of truth. The restored owner resolves those five tokens using the existing scoped `resolveColorHexes`, returning the shape consumed by Canvas2d. The existing canvas appearance listener invalidates the resolved palette when appearance changes.

The focused esbuild fixture first failed on the exact missing export. After the change it linked the actual `ToolRunTrace2dLayer` consumer and shared owner, and managed Chromium and WebKit each resolved all five expected colors under two different CSS roots. The neutral vector is `🧫️trace-palette.json`, the runner is `📜️trace-palette-run.mjs`. The full authored site linkage and native build were not run here.

Live shared source SHA-256 at the end of this check: `ef849d9c49019837204ac237aac4b9f166d48c0ed1cb4cd69f86c7ee8db3b2b6`.
