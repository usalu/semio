# Owned cell revision poll budget

Native run 20261229T171623725Z-62761-4yryzj failed in cell-owned-driver.rs at references to the removed RevisionPollTurn::HASH_BYTES_PER_STEP and work_limit. The current issued turn has one funded poll and copy, capacity and release byte grants; original-poll advances or closes one unit per turn. The adjacent cell driver already admits one effect unit and verifies the returned work and byte receipts.

The owned driver now uses that same one-step contract, passes the exact admitted pending byte amounts and rejects work greater than one or bytes above the pending grants. Its result/receipt recovery, source validation and retirement stay intact. Readback SHA-256 68c0f875cbc798dbf381422ebed817f540a5df3900895d33feebfa77852bcfae.

Ticket source-backed law xlsx-cell-owned-poll-law.ts failed before the edit and passed 20261229T174045826Z-55960-kujqs7; it compares both real callers and actual original-poll one-step operations and uses SQLite as an independent threshold oracle. This is not a Rust typecheck or execution of the full retained future; no competing Cargo build was started.
