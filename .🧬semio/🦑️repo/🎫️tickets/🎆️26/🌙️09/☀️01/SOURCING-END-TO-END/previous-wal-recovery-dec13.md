# Previous WAL Recovery

The managed installer reached replica-engine and found `replay_previous` missing. The replica conflict ledger supplied the exact lost book/load source with SHA-256 `037b2fb623ba90f1d643186bf16bbb587ef8510630ec1afc17033e8876c3dc97`; the recorded winner matched the live source hash, and the sole difference was the complete previous-WAL replay function. That authenticated function was restored.

The first run of the existing TypeScript previous-state tests exposed an independent missing previous-WAL path; the path owner was repaired separately. A ticket fixture subsequently exercised actual TypeScript previous-checkpoint recovery against an independent SQLite selection oracle for G→G, G→G+1, an unrelated prior generation, and a torn prior log before current. All four vectors passed (one test, eight assertions). Book source limits passed. The restored Rust function has not yet been compiled or run by its engine test; the ordinary installer is pending.
