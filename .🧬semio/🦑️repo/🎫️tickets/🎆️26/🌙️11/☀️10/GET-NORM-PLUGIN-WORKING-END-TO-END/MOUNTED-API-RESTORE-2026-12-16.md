# Mounted API restore (2026-12-16)

Lost-update fallout (05:28-05:52 incident) left newer callers in `semio-plugin-instance-typed-ops` against reverted callees. Snapshots in `~/.lv/o/3f08/s/*` and git HEAD hold only the older callees, so the API was reconstructed from the callers and ticket notes (`picker-commit-receipt-recovery-2026-12-13.md`, `📓️claimed-geometry-consumer-2026-12-13.md`).

## Changes
- `🔌️plugin/🧵️retained-command/🔄️full-operation/📃️mounted/🦀️.rs`: `advance_pending_result_page(cx, claimed: Option<(&str filename, &str mime, usize maximum)>)`. With metadata and a Download intent the page source is the claimed handle page: filename, MIME, encoding `semio-claimed-handle-v1`, bytes = admitted queue maximum (`OriginalDownloadCustody::with_claimed_metadata_context`). `None` keeps the ordinary download path.
- `🔌️plugin/🧵️instance/🎟️natural-publication/🎟️picker/🦀️.rs`: new `Commit{operation,revision}`; `PickerPublication.committed: Option<Commit>`; `mark_committed(operation: u64, revision: u64)`.
- `🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/🪆️child-group/🦀️.rs`: second commit site now calls `mark_committed` with the current store revision instead of assigning an `OperationId`.
- `🏪️store/⚙️engine/🎞️live/…/📸️snapshot-reads-and-retained-replacements/🦀️.rs`: added `snapshot_owner_ref` (borrowed `&Arc<P>`), required by `projection-pack.rs` (edited 07:54, in flight by someone else; not incident fallout).

## Verification
- `repo cargo ... check -p semio-plugin-instance-typed-ops --tests`: pass (run 20261216T041134523Z-95463-e36o9s, 159 warnings, no errors).
- en1990 workspace test, run 1: failed compiling `semio-os-store-engine` (missing `snapshot_owner_ref`, now added); other failures were admission-tempfail capacity timeouts, not code errors.
- en1990 workspace test, run 2: not executed; repo refused cargo ingress (installed repo older than checkout contract, background `repo-mcp:install` reinstall running; the earlier reinstall log ends in a `semio-framework-replica-engine` unresolved import `write_checkpoint_kept`). No en1990 verdict yet.
