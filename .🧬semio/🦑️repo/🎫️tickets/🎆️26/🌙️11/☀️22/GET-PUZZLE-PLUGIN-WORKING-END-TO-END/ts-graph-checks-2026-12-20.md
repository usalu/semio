# Puzzle graph and TypeScript checks, 2026-12-20

The localized `repo run @semio-tech/puzzle-5d-react:test` failed during preflight because the live peak-profile module imports a missing cargo admission export, then its sealed fallback received an empty descriptor 3. Native fallbacks used the existing ticket `launch-script.ts` and the cached Bun 1.4.2, or Node Vitest for the React suite.

- Graph generation passed in 2D (two manifests), 3D and 5D (one each).
- Snapshot SQLite source verification passed in 2D, 3D and 5D; 2D presence source verification passed.
- Original work construction passed in 3D (4 tests, 49 assertions) and 5D (1 test, 35 assertions).
- 5D React Vitest passed (1 test); puzzle fill policy passed 73 checks and browser contribution passed.
- 2D graph wire check did not reach tests: native fallback Cargo compiler ingress refused the absent repository launcher and enforcing store. Direct `repo ./📜️script.ts` lacks the issued `SEMIO_SCRIPT_PROVIDERS`; 3D and 5D graph wiring remain unverified. These checks require the Cargo-capable repo path or an independently authorized native harness.

Graph generation wrote the existing generated manifest outputs. No product source was edited. These checks do not establish browser lifecycle or native Cargo behavior.
