# Current portable catalog import contract

The current portable catalog picker computes a flat content claim and requires keepVerified(file, claim, control). The shell import caller had the prior keep property, so a valid signed Puzzle catalog stopped before sending its manifest. The existing mounted signed-Puzzle test reproduced the failure. The caller now passes the current byte staging keepVerified operation, which checks the content claim while retaining the tree. This supersedes the earlier inverse contract noted in document-import-custody-current.md.

All 59 document-load-effects tests passed after the repair, including original manifest delivery, actual staged GLB bytes, and cleanup when the guest rejects the catalog. Focused TypeScript checks of both the picker and caller passed. The fixture compares the stored GLB with the independently constructed source bytes.
