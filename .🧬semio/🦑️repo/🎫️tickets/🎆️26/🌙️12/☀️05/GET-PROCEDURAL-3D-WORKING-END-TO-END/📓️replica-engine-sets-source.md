# Replica engine-sets source

Installer source cut `b34fe8e1c264` reported the missing `semio-framework-replica-engine-sets` source. The current live package manifest's `../../🦀️.rs` resolves to the actual 19,213-byte engine-sets owner, SHA-256 `70d2f7ade5fcc2b37a02a7bcb8a364712c7eace12d6867ad6673826b619eca8d`. The source defines the set table, records and commit/ledger functions referenced by the live engine and engine-follow packages, both of which declare the direct package dependency.

No product edits were required. This is a read-only source-presence and symbol check, not a native compiler or behavioral result; a fresh capture is needed to establish that the previously missing file is included.
