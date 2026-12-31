# Raster release guard refresh

The latest combined preliminary guard run passed 50 tests with 162 assertions in `20261230T093759240Z-14152-wd776n`. The gates cover selection of required packed editor scenarios, source-closure limits for native and WASI, protection against publishing after failed checks, licensing inputs, engine asset identity, drawing history, and preserving the selected component during support refresh.

The initial run in `20261230T093600185Z-9879-ws2h8t` passed 47 tests. Both source profiles rejected a stale fixture that named an unregistered equivalence file. The live and pinned c07 causal roots register the comparison module, which has its own law. Updating the expected suffix to that actual module made both profiles pass with the existing size and line limits. The [closure investigation](causal-closure-fixture-audit-2026-12-30.md) records the source registration.

The engine inventory test’s independent oracle only requires SQLite. The earlier wrapper required the entire unrelated Python test environment, which currently lacks the pinned DeepDiff package. Its oracle now uses the repository’s existing Bun SQLite binding and the same language-neutral fixture. SQLite independently groups every emitted asset by the matching program digest and distinguishes missing and ambiguous matches. The production inventory code is unchanged. The focused result was `20261230T093748550Z-13756-s88czb`.

These are reusable pre-release checks. The final c07 Wasm link, official Vite output, and actual packed Pages browser checks are still pending.
