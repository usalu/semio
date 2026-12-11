# Signed Original Terminal Poll Ownership

A signed upload poll could be suspended while a terminal receipt was consumed by another poll and a replacement opened on the same valid session. The old poll then read its old terminal and cleared the replacement. The actual upload caller and worker regression reproduced this in 20261211T000519134Z-90529-kv0lhv.

Both signed upload and read callers now check exact entry identity after their awaited poll; upload terminal clearing is scoped to the entry observed by that dispatch. The upload suite passed ten cases in 20261211T000612705Z-91093-r1xsr1 and the read suite passed seven cases in 20261211T000559649Z-90963-2mfbzn, including old-poll terminal and replacement on the same session. They use the existing neutral rebind receipt fixture independently checked with SQLite in 20261210T235914437Z-67521-6v5cvk. Store/Hub wire and session were mocked; no real browser or Hub run.
