# Media terminal fault linkage

The channel adapter emits `MediaExportTerminalFault` only for a correlated terminal poll app fault with an admissible notice code. The browser registry distinguishes it from a running-operation fault to clear the handle without canceling, and turns eligible app faults into declared localized notices. Lifecycle lacked all three exports. It now provides the structured `SemioFaultError` subtype, notice wrapper, and scoped app notice lookup using the canonical `faultNoticeText` contract. The collection path also skips canceling an already-terminal poll.

The existing focused media suite initially failed module resolution on the missing export. After the fix Bun resolves the module, but cannot execute this Vitest suite because Bun does not implement `vi.stubGlobal`; the repository suite-aware runner was started separately.

A focused Bun execution passed localized notice, foreign scope rejection, terminal subtype and no-cancel assertions. The suite-aware runner did not return after more than two minutes and was cancelled; the full suite remains unverified.

The media collector now forwards delivery progress at accepted descriptor and validated page boundaries; foreign pages never contribute. The focused Vitest suite passed all 38 tests, including browser audio and video, using the existing Google Chrome executable via the optional `SEMIO_TEST_CHROMIUM_EXECUTABLE` test setting (run 20270101T192025704Z-39989-6wstyt).
