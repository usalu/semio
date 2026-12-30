# Package A: no edit and no save during a file import (2026-12-23)

Patch: `import-safety.patch`. Applies on the current tree, alone and together with `SMALL-FUEL/small-fuel.patch`. **Not compiled.** Framework edit, on hold.

## Rule
A file import owns the document from the announcement of its pages until its operation has published, failed or been retired. Meanwhile every edit and every save answers the existing retryable `document.loading`; its notice exists in English and German. The state is derived from the owners of the import, so it ends with them.

| Phase | Source of the answer |
| --- | --- |
| pages arriving (paged browser route) | mark set when the source is accepted, cleared when the import takes over or the loan ends |
| mount being reserved | mark, valid only while the reservation exists |
| mounted, decoding, publishing | live import operation without publication or fault |

## Refused
- every verb except view and interaction, on the action, command and typed-command paths and in `input_refusal`, which agents and other non-UI callers use too
- an edit that was already running when the import was mounted: refused where it publishes, so it can no longer break the import
- agent and task emits, incoming operations, transactions (prepare and commit), child and archive loads, a second import
- save, archive, archive windows, text, child documents, media export
- remote changes of a shared document wait in their port instead of being lost
- a runtime checkpoint: see "Checkpoint and waiting changes"

## Checkpoint and waiting changes (decided 2026-12-23, patch being extended)

The first version of the patch recorded an importing instance without content. That was wrong: `restore` skips the load for an empty pack, so the instance came back as a valid empty document. It also left waiting changes in the port until the next remote message arrived. Decisions:

1. **Checkpoint.** An import changes nothing in the store until it publishes. A document that had content or history before the import is recorded with that content; after a restore it is the old document and the import is simply gone. An instance that exists only for the import (nothing edited, nothing loaded) is not recorded, nor are its task restarts, so it does not come back at all. Its open ends as a failed open in the shell, which the user can repeat. The other documents are recorded as before.
2. **Waiting changes.** Order of arrival, within the existing limits of the document port. When the import ends, whether published, failed or cancelled, the turn applies them without waiting for another message, and reports merges and conflicts as usual. When half of either limit is reached, the import is cancelled and the changes are applied. A message beyond the full limit is refused with the port's existing error, never accepted and dropped.

## Tests that fail on purpose until their change is applied

All three are in the PDF natural-route tests and run with `lf-fuel`. They are **not regressions**. Any other failure in that run is one.

| Test | Fails until | Expected failure |
| --- | --- | --- |
| `natural_file_route_keeps_a_running_import_safe_from_edits_and_saves` | `IMPORT-SAFETY/import-safety.patch` | findings "… is accepted", "the archive is written", "an edit slips in" |
| `media_route_opens_a_pdf_under_every_small_turn_fuel` | `SMALL-FUEL/small-fuel.patch` | fuels 192 and below; 4096 to 256 must pass already |
| `natural_file_route_exports_images_to_the_recorded_bytes` | no patch: the `file` values in fixture `🖼️image-export-bytes` are recorded after an independent reader confirmed the pixels, **before** `IMAGE-SHARING/image-sharing.patch` | "… wrote <base64>" for all three images |

## Further tests, written, must pass before the patch lands
cancel, password retry, an edit already running at the mount, checkpoint and restore (import-only instance; document with content; second document intact), waiting changes (order, limit, published, failed, cancelled, atomic), the roster of view-only commands, a folder save during an import.

## Unverified
- Whether an abandoned reservation is always retired; if not, the refusal would stay.
- `Ok(None)` from the atomic backbone as "try again later".
- Callers that treat a refused archive as fatal, in particular the shell right after an open.

## State (2026-12-23, evening)

Prepared, applied nowhere, **nothing of the Rust part compiled**. Order: `HOST-SUITES/host-fault-effect.patch`, `SMALL-FUEL/small-fuel.patch` (independent), **`import-safety.patch` (package A)**, `view-only-pdf.patch` (same landing, page editor's command list), later `receipt-race.patch` with package B. All apply in this order without fuzz on a copy of the current tree. `import-safety.v1.patch` is faulty and must not be used. Evidence, commands and crate sizes: `NOTES.md`.

A lands only when it compiles and its full test list passes. The list is written; `NOTES.md` has the commands.

Known limits, not solved by this package:
- **A refused remote message is lost.** Beyond the full port limit (64 messages, 1 MiB) the host closes the document with an error, and while a replacement is pending it ignores the refusal silently. This exists today. Cancelling the import at half the limit makes it unlikely, not impossible. It needs its own fix in the shell's document port.
- **A forwarded action carries no document version.** An edit forwarded before an import into an already open document could arrive after the import has ended. It cannot happen for a file opened into its own new window.

## Found on 2026-12-23, late, and corrected in the patch

1. **Refused edits are final.** The shell repeats a forwarded action after a retryable `document.loading`; the repeat could have reached the new document. Refused writes are now not retryable, reads for saving stay retryable.
2. **A refusal inside a running turn.** Input that arrives during an import gets one error. Input that was already being dispatched when the import was mounted would have failed the turn, during archive loads too; the manifest receiver now answers it with one refusal. A runtime test sends a command, an action and a forwarded action at eight points of an import; `natural_file_route_refuses_a_command_caught_mid_dispatch_by_a_load` holds a real edit half way, starts a file import and an archive load, expects one refusal, the loaded content, no leftovers after maintenance and a working next edit. **Not run yet**, so this is not proven.

## Files of package A (46)
`🧪️tests/🧪️folder-reload-route/🦀️.rs` was added: it calls `document_loading_refusal` with the new argument.
`P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/📄️natural-route/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔒️import-recovery/🔣️.json`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔒️import-runtime/🔣️.json`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔒️import-safety/🔣️.json`
- `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🤝️collaboration/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📚️I18n/🟦️.tsx`
- `🧰️framework/🔨️modules/🛂️manifest/🎬️action-types-and-semantics/🟦️.ts`
- `🧰️framework/🔨️modules/🛂️manifest/🕹️actions/🎯️audience-and-execution/🦀️.rs`
- `🧰️framework/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts`
- `🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/⚖️action-semantics.json`
- `🧰️framework/🔨️modules/🧬️schema/📽️projection/🧾️rows-a-h/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/🧪️waiting-changes/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/🧪️waiting-changes/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️document-load-gate/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/⏳️archive-wait/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/⏳️archive-wait/🧪️tests/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/⏳️archive-wait/🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟦️.ts`
- `P/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs`
- `P/⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📥️natural-source.rs`
- `P/⚛️reactor/🏃️runtime/🧰️ops/📄️document/📥️atomic-receive.rs`
- `P/⚛️reactor/🏃️runtime/🧰️ops/📄️document/🦀️.rs`
- `P/⚛️reactor/📸️checkpoint/🦀️.rs`
- `P/⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs`
- `P/⚛️reactor/🔄️turn/🪜️entry-lifecycle-and-retirement/🦀️.rs`
- `P/⚛️reactor/🔌️app/🦀️.rs`
- `P/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs`
- `P/🧵️instance/👷️jobs/📥️staging/🧷️command-routes/🦀️.rs`
- `P/🧵️instance/📄️docs/📥️staging/🧱️components/🦀️.rs`
- `P/🧵️instance/📄️docs/📥️staging/🧵️instance-root/🦀️.rs`
- `P/🧵️instance/📄️docs/📥️staging/🧾️typed-operations/🦀️.rs`
- `P/🧵️instance/📄️docs/🦠️envelope/📥️staging/🧷️command-routes/🦀️.rs`
- `P/🧵️instance/📥️staging/🚪️ingress/🦀️.rs`
- `P/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs`
- `P/🧵️instance/📨️dispatch/📥️staging/🎟️producers/🦀️.rs`
- `P/🧵️instance/📨️dispatch/📥️staging/📤️emit/🦀️.rs`
- `P/🧵️instance/🔌️plugin-app-impl/🎟️natural-publication/🦀️.rs`
- `P/🧵️instance/🔌️plugin-app-impl/🎟️picker-publication/🦀️.rs`
- `P/🧵️instance/🔌️plugin-app-impl/🦀️.rs`
- `P/🧵️instance/🧱️construction/🧺️sources/🦀️.rs`
- `P/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs`
- `P/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`
- `P/🧵️instance/🪢️members/📥️staging/🔀️transactions/🦀️.rs`
