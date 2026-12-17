# Fleet uploader denial

The detached uploader deferred a credential-denied state repeatedly, retaining spool pins. The existing bilingual 401/403 spool contract hung before the fix. The uploader now waits for in-flight work to settle, drops queued jobs only while the same identity owns the uploader, releases pins in its existing cleanup, records one bilingual denial and leaves transient outage retry unchanged. The client persists its existing identity-scoped denial for 401 and write 403, and disables subsequent uploads for that identity during the denial interval; a different identity remains eligible.

Pinned Bun executed the existing HTTP server oracle for both denial statuses plus a new HEAD 403 and PUT 503 non-denial case: 3 tests and 40 assertions passed. The repository typecheck attempt was stopped before completion to reduce competing host demand; it has no verdict.
