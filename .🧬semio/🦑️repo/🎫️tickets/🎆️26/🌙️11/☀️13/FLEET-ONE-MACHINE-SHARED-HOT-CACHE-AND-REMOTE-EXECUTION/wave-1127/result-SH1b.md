ready to land: SH1b (15 files, after SH1a) and SH1e (11 files, after SH1b); proven on a live+SH1a+SH1b+SH1e overlay, not with `repo stage chain` (the installed repo has no `stage chain` verb).

## Dedupe findings
- `repo typecheck` already self-heals through `ensureTypecheckCompilerV1`, and every catalogue command with `requires: dependencies` already heals a dangling `node_modules` through `dependencyGateV1` / `ensureRootDependenciesV1`. Not rebuilt.
- SH1a, LT2c and the queued stages do not touch the two remaining gaps: (1) `repo verify typescript-project` called `typescriptCompilerFileV1()` synchronously and threw the `typescript-compiler-absent` text; (2) the Go launcher refused a dangling generation link into another store (`foreign-store` fixture row, `namespaceDangling`), which is exactly what moving the machine state produces.
- SH1b closes both with one shared rule (`🩹️namespace-health`): healthy, absent, detached (dangling link into a former store of this checkout: its `.cache`, the default state dir, the declared dir) or foreign (other stores stay refused with the recipe).

## Before / after
- Before: dangling link into the old store -> launcher refusal text; verify typescript-project -> text-only refusal.
- After: Go classifies former-store links as detached and hands over; TS heals via `dependencies ensure` (stamp bypassed) and then proceeds; foreign links are still refused.
- Tests: namespace-health 16 + machine-state/protection/migration 38, 0 fail (54 across 4 files, with Python oracles `health.py`, `migration.py`); Go: `TestWorkspaceDetached` (new rows `former-checkout-store`, `former-default-store`), `TestDetachedWorkspaceTargetEqualsTheFixture`, `TestFormerMachinePaths`, machine-state tests pass. Restricted tsc over the changed files: clean except the pre-existing `remote-cache/sealed` Headers error.
- Not mine, environmental in the overlay: registry/typescript-project live-workspace tests need git and the root script; Go `TestRuntimePinSelectionAndLocation`, `TestInvocationRepositoryPrefix`, `TestRouteVectors` (fixture lacks `test-rust`) fail on live sources as well.

## Follow-ups
1. `healTypescriptCompilerV1` is wired only into verify typescript-project; other sync compiler callers still throw.
2. No `repo cache migrate-state` verb, project registration or SH1c doctor area; the migration is a repo script (`.../🏠️machine-state/🚚️migration/📜️script.ts migrate [--dry-run] [--json]`).
3. Absolute paths in receipts are restored by `dependencies ensure` after a migration.
4. Peer processes holding state cannot be detected before the move.
5. Rust spelling of the former-store rule is not done.
6. The migrate script was proven through its library entry and a real rename in the Python oracle, never end to end against a real checkout (by instruction).
7. The macOS mount-table read relies on `/sbin/mount`.
