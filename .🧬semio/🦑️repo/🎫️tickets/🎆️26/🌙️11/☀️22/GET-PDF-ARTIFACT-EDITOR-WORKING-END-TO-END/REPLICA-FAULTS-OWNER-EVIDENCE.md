# Replica Faults Owner Evidence

The live replica engine declares `#[path = "🚧️faults/🦀️.rs"] pub mod faults`, and that directory and file are absent. The engine constructs `Faults`, records and resolves read faults and quarantined events; the follow module records apply and blob faults; the daemon publishes `faults.findings(4)`. The engine tests inspect `faults.open()`. The missing owner therefore affects shared-worktree error tracking and quarantine, rather than being an unused module declaration.

Searches of live Rust sources found no other `Faults` definition or `resolve_reads` implementation, and the same exact path is absent in HEAD, read-only Git history, and the repository `.cache` file inventory. No authoritative prior implementation was found in the ticket corpus. The engine is a recently added and concurrently modified source file. On the final check the missing path remained absent.

No substitute or stub was created: the call sites do not uniquely define deduplication, fault resolution, finding serialization, or retention semantics. The replica owner needs to supply the intended module or identify an exact existing implementation. No compiler build, installation or disk cleanup was started in this audit.
