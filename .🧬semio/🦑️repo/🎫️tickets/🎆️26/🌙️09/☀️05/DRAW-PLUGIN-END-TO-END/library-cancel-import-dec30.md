# Cancel during portable document import

A Cancel or library unmount after a file was picked did not reach the pending library import. The import could publish a document and pin blobs after cancellation, without switching to it. The paused blob-retention regression reproduced publication before the fix.

The UI now passes its operation signal through library import and the browser blob-store port. Import checks cancellation after retention and during atomic publication; if cancellation wins, held blobs are released and no row, head, event or cue is published. A committed transaction remains intact even when cancellation arrives before the import promise returns. Existing durable identity retirement remains in effect.

The language-neutral fixture covers the blob-retention and publication stages; a SQLite transaction independently confirms the rollback result. Forced interleavings test cancellation after retention, within publication and after commit. Mounted tests exercise Cancel and library unmount.

Validation: 65 browser-store/library/archive tests passed with 394 assertions; 34 mounted DocumentLibrary Vitest tests passed. The unmount scenario verifies component cleanup and does not claim that a native file picker already shown can be dismissed.
