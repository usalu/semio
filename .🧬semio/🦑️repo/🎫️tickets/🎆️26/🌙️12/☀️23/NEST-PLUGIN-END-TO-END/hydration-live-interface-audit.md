# Live hydration interface audit

The managed 6756 source had been retired, so this is a current-source audit only. Member-open calls to `from_admitted_genesis` and `from_decoded_pack`, and the archive call to `from_verified_pack`, match current constructor argument order and count. The previous missing enum arm and retained-grant path have independent checks recorded in their ticket notes. No stale hydration `open_from_head` production call was found.

The live archive owner now includes an incremental head scanner path that appeared after the replay-only change. Its named job and layout are publicly re-exported, its layout fields and paged selection call agree with their current owner declarations, and its snapshot offer call matches the hydration method signature. This inspection is limited to direct source interfaces and is not an authoritative compiler or behavior test.
