# VIT result: vitest/config in the launcher closure (g1-m02 workspace stage)

## Done
- Traced the static + literal-dynamic import graph from `🏃️process/🧩️artifact-package/🔌️provider/🟦️.ts` (script `🗑️generated/vit/trace.py`): 1855 files, zero `vitest` specifiers. `test-file/🧪️vitest/🟦️.ts` (the only module with `await import("vitest/config")`) is NOT in the closure; only `test-file/🧪️vitest/📍️declarations/🟦️.ts` is.
- The edge was already cut by CB2 (see result-cb2.md): `snapshot/🧊️frozen/📋️used/🟦️.ts` imports the declarations module, and `test-file/🟦️.ts` takes `TestFileVitestOwnerV1` by `import type` from declarations. The importer chain quoted in the g1-m02 fault (`used <- test-file/vitest/🟦️.ts`) is the pre-CB2 tree (fix landed ~09:01); the 153 attempts are against a stale worker replica / older head, not the current tree.
- New guard test in `📸️snapshot/🧊️frozen/📋️used/🧪️tests/🟦️.ts`: the real import closure of the provider module has no node_modules file and no `vitest` external.
- Vitest-importing runtime-adjacent modules (`test-file/🏃️run`, `⌨️command`, `🧱️prerequisites`, `🎯️affected`) are not reachable from the provider.

## Verified by
- `repo test-file .../📋️used/🧪️tests/🟦️.ts`: 5/5 before, 6/6 after the new test (runs 20261211T115538761Z-12750-lms15v, 20261211T115816570Z-16985-ke293c).

## Not done
- No code change was needed at the current tree. Not verified on g1-m02 itself: it must receive the current replica (CB2 files). If m02 still fails after catching up, re-read its newest readiness error: the chain should no longer contain `test-file/vitest`.
