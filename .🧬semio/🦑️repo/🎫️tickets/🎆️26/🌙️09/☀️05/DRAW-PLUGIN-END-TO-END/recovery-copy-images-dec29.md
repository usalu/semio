# Recovery copy image integrity

Opening a previously stored drawing as a new document used to replace a reference-read failure with an empty list and ignore missing results from the blob hold operation. A transient storage failure or missing image could therefore yield a successful copy without its images. The original drawing remained intact.

The browser library now owns the version-copy operation. It reads references before creating the copy, requires every referenced blob to be held, writes the selected archive, and removes the incomplete copy and partial holds if a later step fails. The shell recovery actions use this operation and retain their existing unreadable-document error path.

The language-neutral scenarios and browser-library tests cover a complete previous archive, unreadable references, missing images, a partially failed hold, and a refused write. The light Bun suite passed 11 tests. Browser-level recovery interaction and a full frontend typecheck were not run in this bounded check.
