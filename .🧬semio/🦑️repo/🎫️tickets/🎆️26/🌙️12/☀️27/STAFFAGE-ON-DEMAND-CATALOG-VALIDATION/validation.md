# On-demand catalog validation

The strict asset and manifest validator is imported through a dynamic catalog boundary. Embedded release findings and streamed development findings retain their existing handling. Documents without findings load the validator before their rows settle, preserving invalid-row results and revisions. The complete-manifest check is requested only after all categories and any rendition index settle; it caches its result and rejects stale results when loaded categories change. `loadAll` waits for the check.

The existing catalog-loading suite, extended with exact custom-catalog comparisons to `validateAsset` and `validateManifest`, passed 21 tests with one long test skipped. The TypeScript project check passed. The same suite passed before the change. A Chromium/Playwright cold-phone prototype trace (390×844) observed 345 requests and no request for the catalog validation boundary; this does not establish total retained bytes or production transfer savings. `cold.cjs` reproduces the trace.

`repo test-file` exited 75 without running because the installed executable reads capacity ledger format 10 while an active row uses 11 (blocker g1-m03-467). Native Vitest and TypeScript were used as the authorized fallback. The full authored archive long proof was started separately and its final status is recorded below.

Frozen source SHA-256: catalog `494278884c2e74bd1357863596b661f289b38cb1c07b340ed2f4f7cdba822779`; validation boundary `99fa138e24099550b24693eedd4e0c6e675ae013727914c786958dfed8bee4ce`.

The full authored-archive long test was stopped after approximately seven minutes in the Vite transform process with no test verdict; it did not establish the bundled archive result. Blocker g1-m03-469 records the unreported transform cost. The existing long-test expectation remains in place for a completed run.
