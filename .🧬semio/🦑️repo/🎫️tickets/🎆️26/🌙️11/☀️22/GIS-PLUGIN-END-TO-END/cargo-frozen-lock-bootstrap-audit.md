# Cargo frozen-lock bootstrap repair — 2026-12-04

The live Cargo grant cutover had consumers for two absent exports: cargoFrozenLockCommandV1 in the process tool runner and cargoLockCommandV1 in repository dependency, host-capacity and workspace consumers. All other imports of that producer resolved at inspection. The process-owned schema and producer now define the two classifiers: update and generate-lockfile are lock-only; a frozen lock action additionally needs an actual --offline or --frozen flag before the Cargo argument delimiter, excluding option values. Compile commands and forwarded program arguments do not qualify.

The workspace lock-only routing now uses that same frozen classifier instead of inspecting all argument strings, which could incorrectly treat a forwarded --offline after -- as permission to bypass preparation. No compiler or lockfile custody semantics were otherwise changed.

Repo tools exec --light starts again. The new language-neutral fixture passed its Bun/SQLite independent oracle test (1 test, 36 assertions); direct invocation of the real workspace classifier also passed offline-update, forwarded-option and compile checks. No service or heavy build ran.
