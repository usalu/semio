# Doctor storage facts oracle

The [Node fixture oracle](doctor-storage-facts-oracle.cjs) uses the current Rust fixture's private file layouts. It creates each layout inside the ticket's generated area, selects the anchor and payload names from the directory protocol, and derives partition state using physical file types and filesystem device IDs. File modification times supply publication ages. The oracle observes the swap marker, publication intent, and publication receipt in order and removes its scratch directory when done.

Strict Ajv validation consumes the current authored `StorageFacts` and `PartitionFacts` schemas. The checker compares each filesystem-derived row with the portable fixture, binds the field inventory to the Rust projection, and exercises rejection of a mounted state, an unknown publication, a negative age, and an extra field. The oracle does not open a repository partition or run the native doctor command.

Run `20261216T235010121Z-59997-yf9kzj` passed all nine physical cases and rejected all four malformed rows. No doctor files or cache custody changed.
