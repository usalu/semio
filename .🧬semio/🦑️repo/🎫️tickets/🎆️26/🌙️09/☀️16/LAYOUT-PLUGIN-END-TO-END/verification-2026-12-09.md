# Layout verification on 2026-12-09

## Discovery and type checking

`repo run @semio-tech/layout-js:test` initially stopped during graph loading. The Blueprint window imported its config from a sibling directory that no longer exists. A direct strict compiler check reproduced TS2307. Blueprint now imports its own generated config, and Preview explicitly imports its separate generated config. The existing window ownership oracle exercises both declarations against the shared cases, AJV schemas, and JSON Patch output.

The focused strict compiler and window ownership check passed. The package's strict compiler invocation passed. The development route contract passed against the authored Specific contribution and the independent TOML and JSON Schema parsers.

## Component and browser

The canonical browser exercise is [browser-react-journey.mjs](browser-react-journey.mjs). It uses the actual editor to change and restore document state, checks exported SVG, PNG and PDF, and reopens the emitted archive in a new owner. [Runtime verification notes](runtime-verification-2026-12-09.md) record the current run.

## Tooling

`repo test-file` refused an uncaptured Tailwind import while examining the unrelated CAD Vitest configuration. Focused TypeScript checks used Bun under the repo capacity gate. The initially installed native Cargo ingress rejected the checkout's newer Cargo contract. The native archive and browser results are tracked independently of the TypeScript checks.
