# BREP topology linkage

The authored topology module exports `readTopology` through CommonJS. A focused Vite production build accepts a named CommonJS import and emits a working property access. The distribution preflight instead converted CommonJS with esbuild as ESM, exposing only a default export to Rollup and falsely reporting the named export missing.

The preflight now uses Vite’s own CommonJS plugin. The neutral fixture exercises default and named imports and compares runtime with esbuild; existing negative tests still verify missing ESM exports and files. The focused six-test suite passes.
