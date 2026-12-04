# Natural-scope Save readback failure

The funded local suite reported 42 passed and one failed: the Save fixture expected a third worker dispatch after persisted status, but observed two. This assertion predates the current direct-read contract and does not establish a product Save failure.

`awaitVerifiedReadbackV1` in the local-catalog acknowledgment owner submits and initially probes, then on persisted status invokes the supplied `read` and retries missing, stale or failed readbacks. It probes on status only when no direct reader exists. The natural Save scope supplies a direct persisted-local-only folder endpoint read and accepts the exact captured archive bytes. Its fixture entry lacks `persistenceBindings`, so the direct read currently throws and is retried; the other passing fixture cases send archive observer events directly and do not prove the folder read.

A focused correction supplies a valid folder binding and controlled fetch results: false status causes no read; true status starts direct read; stale bytes cause no download and a retry; exact bytes permit download. This checks current readback semantics without treating persisted status as proof. No source was changed or suite launched in this audit.
