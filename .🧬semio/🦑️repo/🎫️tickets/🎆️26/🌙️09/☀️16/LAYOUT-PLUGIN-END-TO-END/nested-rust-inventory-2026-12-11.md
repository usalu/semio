# Nested Rust Mount Inventory

The read-only inventory correlates every kernel mount at or below the parent with exactly one declared parent or shard image and the image's mounted system entity. It returns the image's whole-device identifier and omits declared shards that are detached. Unknown descendants, duplicates, partial mappings, conflicting devices and malformed mount output fail closed. Darwin APFS uses a synthesized mounted volume device distinct from the first whole image device, so both identities are checked separately.

The caller must validate the entire shard ledger without accepting a torn final event, hold its exclusive lock and each relevant shard lease, verify backing file identity, and repeat the inventory around every effect. This module does not perform those actions or detach anything. The mount table producer invokes `/sbin/mount` through an injected owned command runner, which must capture the complete bounded output. The owned command funnel passes explicit system paths unchanged.

The focused Bun fixture passed three tests and twelve assertions, including a SQLite join oracle. No real mount, detach or heavy build was run. The real `hdiutil info -plist` output was read only to confirm the whole image and synthesized APFS device relationship.
