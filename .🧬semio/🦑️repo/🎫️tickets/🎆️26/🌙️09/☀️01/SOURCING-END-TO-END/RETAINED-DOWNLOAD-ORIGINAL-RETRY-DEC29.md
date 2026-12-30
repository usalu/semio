# Retained download original handoff

The active retained-command `Publish` phase used `complete_download`, which does not charge the original download and ephemeral transfer and turned a busy completion lock into a terminal fault. The phase now calls the existing `complete_download_with_ephemeral_original` with the original holders, waits on a busy receiver or insufficient grant, and advances only after their paid transfer. Refusal still faults while leaving the exact holders available for controlled close. The ordinary mutation-emission path retains its existing metadata charge.

The existing mounted download law now checks 64 busy turns followed by successful publication and the existing cancellation case. Its neutral retry fixture was checked by a lodash oracle. The Rust law is authored but has not been run; the active native build predates this change. A targeted `repo limits` reported an existing `eprintln!` violation at retained-command-job line 508, outside the changed publication block. No second native job was started.

The current Sourcing geometry worker still drives the shared preview cache and `Evaluation::new` through unfunded synchronous construction; the cache totals key does not retain the exact definition and stock-givens owners. This change does not certify Stock measurements or expose a Stock export action.
