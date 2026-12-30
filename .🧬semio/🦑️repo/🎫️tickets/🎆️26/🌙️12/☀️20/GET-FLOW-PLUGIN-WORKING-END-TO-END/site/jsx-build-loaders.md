# JSX in native bundles and captured source

The managed Flow WebAssembly run `20261227T043005938Z-89832-jzdwcl` answered and verified its graph plan, then failed execution while parsing the NodeGraph React surface as TypeScript without JSX. The live source scanner now identifies JSX and TSX. Both the native wrapper bundler and the checksum-bound Bun loader still discarded the JSX part of their loader selection.

Both paths now use the same path-based source loader as the scanner. Automatic JSX imports go through the runtime adapter and the capture scanner records the exact production JSX runtime import before captured code requests it. NodeGraph’s actual source passed the independent TypeScript parser and the capture scanner reported 45 references including `react/jsx-runtime` (run `20261227T051656155Z-5033-ijidq7`).

The portable fixture reproduces the former TSX and JSX loader errors (run `20261227T051152768Z-92159-twpkmz`). With the repair, the actual native wrapper bundle and captured runtime execute both cases and match the direct Bun runtime and TypeScript oracle. Five tests and 34 assertions passed in `20261227T051635570Z-4317-fw7l3p`. The real Flow binary remains pending. Relative custom JSX runtime resolution has a separate [audit](jsx-runtime-resolver-audit.md).

The resolver follow-up added and verified an exact importer mapping for a relative custom JSX runtime. The combined source-capture, diagnostics and native-bundle suite passed 13 tests and 283 assertions after the merge (run `20261227T052908529Z-41729-68tzny`). It covers the installed React runtime, a captured extensionless runtime, and refusal of a generated import authorized for a different importer or for no importer.

The latest shared working tree passed the same 13 tests and 283 assertions at 06:15 UTC (`20261227T061524468Z-61952-q5mdou`). The Graph-unavailable renderer file referenced by engine omission is present in this checkout (`20261227T061441446Z-60352-i12w5m`). The direct browser producer builds continue without requiring a tool promotion. No shared tool-builder source was reapplied after this check.
