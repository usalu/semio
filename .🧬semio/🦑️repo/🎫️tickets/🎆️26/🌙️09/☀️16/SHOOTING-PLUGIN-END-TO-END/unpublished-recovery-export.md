# Unpublished Recovery Export

The earlier browser-route law log reported that the live build tool could not import `NativeUnpublishedRecoveryBusyV1` and fell back to generation `3d4ffab6ea01`. The current `📦️unpublished/🟦️.ts` already exports that class and `nativeUnpublishedReleaseV1`; the cleanup command imports them directly. A fresh Bun import of both the owner and the complete cleanup command succeeded, so no production edit was made.

The existing focused recovery test passed one test and six assertions, including its independent SQLite verdict. The earlier browser-route law invocation also used Bun test paths without the required `./` prefix and exited before running those tests; that failure is distinct from the now-resolved live import observation.
