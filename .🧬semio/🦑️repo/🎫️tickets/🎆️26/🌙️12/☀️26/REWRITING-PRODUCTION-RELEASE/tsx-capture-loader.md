# TSX capture loader

The authorizer literal-site scanner selected `ts` for every `.tsx` file and `js` for `.jsx`, although the runtime source interface supports `tsx` and `jsx`. The actual NodeGraph source passed TypeScript TSX parsing but reproduced the promotion error when scanned as TS (run `20261227T055014769Z-70440-17fn4e`). The scanner now selects the JSX-aware loader by suffix and preserves the inline type-only import treatment for TSX.

The regression scans the exact NodeGraph source and a small TSX import, independently checking the source with the TypeScript parser; it passes (`20261227T055028040Z-73604-3s4w7u`). The existing authorizer sites suite also passes eight tests and 317 assertions (`20261227T055045210Z-78278-8fy0wb`). Full promotion remains to be verified by the parent.


## Captured Node execution and strict parse

The shared pure TSX transform invokes the admitted TypeScript image with ReactJSX, ESNext and verbatim module syntax, and rejects error diagnostics before V8 parses the emitted module. A missing closing JSX tag otherwise transpiles into valid JavaScript; this was verified independently (20261227T061821023Z-23790-hh03e6). The Node loader admits bounded compiler bytes only when their version and SHA-256 marker match every captured JSX row; the bytes are evaluated with builtins-only CJS requires. The authorizer declares the emitted runtime imports.

Strict-parse proof keys include compiler marker, transform program and registered Node executable; unchanged JSX is checked again under the current identity when a receipt is reused. The focused V8 fixture passes 7 tests / 96 assertions (20261227T064033297Z-62125-kjkf78); proof identity isolation passes 20261227T063204741Z-37556-yc7jbv; exact-source promotion regressions pass 20261227T063416806Z-44585-dek9rt. The real captured Node fixture verifies normal JSX plus wrong or missing compiler authority, undeclared runtime, wrong or absent installed package version, and optional absent query (20261227T064121369Z-64158-47v21v). Node and Bun loader length bounds pass 20261227T064033288Z-62124-tx28mo.
