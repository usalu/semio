# Raster support fixtures — 2026-12-28

The shell choice fixture now records delivered release order through the current shell-owned `toolChoiceForShellV1(shell).delivers` API. Its existing neutral cases and independent SQLite ordering oracle remain intact. The rapid drawing mock now models registration, key-time capture and waiting for the transition witness before reading it; this mirrors the current gate's ordering without changing production code.

Focused Bun run 20261228T211127231Z-60797-96zlua: 9 passed, 0 failed across `site/raster-shell-choice.test.ts` and `site/raster-smoke-contract.test.ts`. This is mocked gate-contract coverage, not a browser acceptance run. The broader support suite reported other failures outside this scoped repair; it was not rerun here.
