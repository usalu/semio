# Worker close imports

The close-receipt wire owner, schema and tests arrived from a concurrent writer and passed its two tests. The store worker close-preparation owner was absent; added a per-document admission barrier that waits for admitted work and folder settlement, reports ready, unsaved or stale, and reopens admission after unsuccessful preparation. Its focused close tests and the folder close barrier test passed.

The folder durability test now expects quota-exceeded for HTTP 507 and retains folder-write-failed for 403, matching the provider and Shell status. The combined close preparation, wire and folder suites pass 14 tests and 67 assertions. A concurrent change coalesces duplicate close preparations, and the focused test follows that behavior. Typecheck was started but stopped without a result to avoid competing with the active release. No Vite build was run.
