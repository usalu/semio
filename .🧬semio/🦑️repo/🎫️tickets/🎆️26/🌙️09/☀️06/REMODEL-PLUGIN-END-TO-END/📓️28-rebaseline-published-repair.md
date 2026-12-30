# Receive-only publication witnesses

The TypeScript replica's receive-only publisher omitted the required
already-published flag when deciding whether a local file represented an
edit made after retirement. The unmodified publisher left a newer-stamped
copy of an older published file in place instead of restoring the current
head. It now resolves the candidate's existing path and content against
the same held head history and journal used by materialization. A single
batched lookup supplies the witnessed paths to the decision.

The actual scratch replica regression went red before the change and
passed after it, with the original journal head restored and no local
publication for that path. The neutral event fixture uses SQLite for an
independent published-content and latest-head check. The full scratch
suite passed 8 and failed 7. A Bun-only in-memory baseline import withheld
the new publisher witness without editing the live source. It reproduced
the same seven failures plus the new regression. Those other seven cases
remain open, and no live replica or fleet publication was invoked here.

The adjacent strict errors for an optional event digest and previously
emitted open-set diagnostics were aligned with their current runtime
behavior. Native uses a store-wide publication-hash witness in its
comparable receive-only check. This TypeScript repair follows its existing
path-specific materialization contract and does not establish cross-path
parity with native.
