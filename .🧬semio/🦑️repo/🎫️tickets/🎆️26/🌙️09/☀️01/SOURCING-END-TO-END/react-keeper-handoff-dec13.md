# React Keeper Handoff — 2026-12-13

The active ticket watcher had lost the link to the existing keeper handshake: it wrote the genuine managed readiness receipt and immediately began journeys. The dedicated supervisor waited for a source-ready signal the watcher never emitted. This would leave no guaranteed source hold for the History handoff.

When `SOURCING_KEEPER_OWNER_DIR` is set, the watcher now verifies the direct generated attempt and launcher PID, writes the exact owner/cut/ingress readiness signal, and waits for the existing keeper acknowledgment before any journey. It revalidates the serving receipt and component bytes after acknowledgment. The ordinary route without that environment variable is unchanged.

The regression first failed against the missing signal; after repair the handshake and keeper suites passed 4 tests and 18 assertions, including mismatched owner, cut and ingress, owner exit, timeout, and watcher ordering. The actual browser and separate source hold remain untested until service readiness. The current carrier-width SQLite/UTF-8 oracle also remains green.
