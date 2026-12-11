# Strict Rust Reclaim Prerequisite

The governed Rust wait route now chooses a Darwin port with strict nonforced detach. A failed normal or cleanup detach is returned immediately, even for latched or quiescent volumes. Other callers retain their existing policy. A language-neutral fixture covers both phases and existing force policies; the test uses mocked command runners and a SQLite oracle. The wait fixture checks the option passed by the real route.

This is only a prerequisite: it does not inventory or lease nested mounts and does not reconcile a parent detach that may have completed before an error or cancellation. The existing nested-reclaim review remains applicable. No real mount, detach, or heavy build was initiated. The wait fixture had become stale after the maintenance source moved and was updated for its current source and root capability contract.

Repo test-file requests were submitted for the focused fixture and the governed wait fixture; both remained pending governed execution and were cancelled without a result.

TypeScript transpilation reported no syntax diagnostics for the changed implementation and both focused tests; this is not a typecheck or an execution result.
