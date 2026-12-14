# Prepared Descriptor Emitter Verification — 2026-12-12

The prepared playground imported a descriptor emitter verifier that the emitter module did not export. The emitter now verifies the selected pin through the existing pinned artifact reader while the actual prepared component cut is held. It checks the issued invocation and lease, prototype owner and platform, binary/receipt/index identity, exact compiler workspace/cwd/manifest against the held cut, captured toolchain input, source and Cargo freshness, artifact recheck and continued cut authority.

The existing prepared-pin suite first failed for the missing function, then passed all nine cases under repo-managed Bun in run 20261212T064331517Z-32433-5xhvli. Its verifier tests extract the actual product function and use controlled ports; they are not a live retained-artifact integration. The actual prepared module imported successfully under Bun in run 20261212T064331518Z-32434-cvwni3. No native build was launched.

## Shared CAD selection

The initial playground plan and held-cut expected plan now call the same emitter selector with the actual pin status, variant and source-cut digest. The selector includes the emitter for a pinned CAD retained cut; ordinary Layout and unretained pinned CAD retain their existing selection. The new selector matrix first failed for the missing case, then passed; the final CAD test also checks both actual call sites use the same request facts (run 20261212T064625594Z-33911-zjizbl). The combined CAD and held-pin suites passed 11 tests (run 20261212T064601980Z-33707-a6davh). These tests do not exercise a live held source cut.
