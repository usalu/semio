# Archive Capability Compiler Preflight

The pinned model cut `a04308f4affe` failed in `wFX1eXM` with two E0599 diagnostics. Live source has changed since that cut:

- The stale forwarding method calling `DecodedAppCommandOwner::archive_parent_pages_mut` was removed from `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs`. A live OS source scan found no remaining occurrence of that method name. The decoded owner remains byte-identical to the cut and has no such method.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/📥️paged-parent.rs` has since gained `command_backing`, `from_command`, and `is_command_backing`, satisfying the named live staging call.

The current paged command cursor yields an ordinary `AppCommand::LoadDocumentArchive { seq, archive }`. The live plugin exchange passes `None` to `arm_load_document_archive`, which dispatches that branch to `begin_document_archive_load` with retained archive admission. The optional `Some(pages)` branch calls `begin_command_document_archive_load`, but no production caller supplying it was identified in the bounded OS scan. This establishes how the current source avoids the specific missing method; it does not prove equivalence of paged-parent custody or large-archive behavior. No code was changed, and no compiler or runtime test was run. A fresh captured build is required to verify the two E0599 fixes and any subsequent errors.
