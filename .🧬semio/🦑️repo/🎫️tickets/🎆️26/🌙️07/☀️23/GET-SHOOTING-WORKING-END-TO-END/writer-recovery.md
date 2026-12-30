# Writer recovery cutover

The browser document writer registry serializes recovery with opens and releases for the same key. It verifies the old binding by object identity, owner and live tab epoch, then reserves the successor against attachments on other keys. The callback receives a fresh binding retaining the same epoch. A successful callback installs that exact object only while the epoch remains live; the tagged result retains any attached receipt if adoption fails after an epoch loss. Recovery does not claim or release the tab. A delayed release of the old binding therefore cannot release the successor's claim.

The neutral recovery fixture and SQLite oracle exercise the key and epoch cutover, identity fencing, delayed release, in-flight exclusion and lost-epoch receipt. The focused Bun test passed all four cases and 42 assertions (run `20261229T201218109Z-77542-js98fp`). Repository typecheck could not be admitted due to host capacity.

The browser owner lifecycle fixture verifies the same document ID and key, rejection and exact closure of a stale attachment, successor receipt and binding, retained epoch, ignored old release, and a competing viewer. It also renders an equivalent host object while attachment is in flight. The focused Chrome run `20261229T202321741Z-2023-1nsnz5` passed.

The Shooting recovery identity fixture seeds asset and camera identities 1 through 128 in a packed restored document. Command tests dispatch the real import and save operations and assert that each creates a new identity while retaining the existing entries. These native tests were not run in this task to avoid a duplicative heavy build.
