# Stripped-Import Audit (2026-12-07, ~19:00)

**Why:** the native-build suites failed because the bulk refactor removed `import { spawnSync } from "node:child_process"` from two test files that still call it (fixed by the graph agent).

**Method:** `stripped-imports-scan.py` reads `git diff HEAD` for TS/MJS/MTS/TSX files. For every removed `import` line it checks whether a name it bound is still used in the live file without any import binding it. Template-string bodies are skipped.

**Result:** 338 files have removed imports. The scan flagged 3 suspects, and all 3 are false positives:
- `execution` in `host-capacity/⌨️command`: it matched the `owned-execution` path segment inside a string.
- `cargoWorkspaceForManifest` and `cargoWorkspaceMembers` in `🔬️test-file`: both are bound locally through `createRequire(...)` destructuring.

No other live file is missing an import that the refactor stripped.
