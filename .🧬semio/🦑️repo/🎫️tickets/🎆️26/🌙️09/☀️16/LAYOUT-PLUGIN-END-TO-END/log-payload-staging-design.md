# LOG Payload Staging Design

LOG currently stores a payload as one event under PAYLOAD_TABLE and stages its bytes in one Vec, capped at 496 KiB. The event log can atomically commit bounded events, but has no atomic rename or existing streamed writer. Its normal source owns one indexed record.

The schema-first prototype in the LOG payload-chunks folder defines a fixed manifest and chunk key; it is not connected to production. A complete LOG-native implementation needs a transactionally allocated persistent stage identifier, bounded chunk append and incremental hashing, an atomic manifest plus committed-stage marker, and source reads that validate and traverse the exact manifest. An uncommitted stage must be reclaimable after cancellation and crash. Because multiple processes may share the same LOG file, recovery must first acquire an exact cross-process stage lease; a marker alone cannot prove abandonment. Deletion and compaction must preserve active source leases and reclaim chunks in bounded turns. Existing put and source paths must use the same representation.

No LOG ingress support has been enabled. A Node DataView independently checked the prototype fixture encoding, but the Rust codec and backend behavior have not been tested or compiled.
