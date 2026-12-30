# Disposable archive inspection custody

Two consecutive replacements could each mount a disposable guest while the previous guest was still returning its original archive inputs. A language-neutral fixture reproduces the overlap and uses SQLite to count simultaneously held guest identities.

Inspection now serializes the disposable guest by document entry and exact plugin handle. A replacement waits for the current guest to close before copying its own archive or starting another instance. Cancellation removes that waiter immediately. If guest closure fails, the same owner remains unavailable, so another replacement cannot compound outstanding work or acknowledge an uncertain receipt. A different plugin handle has its own lifecycle.

The original regression reproduced two overlapping guests. The final focused run passed 22 archive recovery, replay wire and client tests with 100 Bun assertions, along with independent SQLite and Protobuf assertions. The exact release browser acceptance remains pending.
