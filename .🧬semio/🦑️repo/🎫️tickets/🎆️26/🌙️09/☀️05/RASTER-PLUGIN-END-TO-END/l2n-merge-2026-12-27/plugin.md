# 🔌️ l2n merge, plugin/store/runtime area (2026-12-27)

Nothing was compiled and nothing was written into live.

## The second error: why a load left its slot busy
- A guest holds 2 load slots (`DOCUMENT_ARCHIVE_LOAD_SLOTS`), picked by `operation % 2`; the operation is the host's admission sequence.
- A poll that ran into the identity refusal answered an error after the load was already `Ready`.
- The host driver (`ArchiveTransfer.drive`) gives up on a refused poll and never sends `AcknowledgeDocumentArchiveLoad`, so the slot stays occupied.
- A later load whose operation selects that slot is refused with "identity is already live or its fixed slot is occupied".
- Fix: `poll_document_archive_load` releases the slot itself before it answers the refusal (`failed-load-releases-slot.patch`, part of `identity-and-slot-port.patch`).

## Ported by intent into `~/.l/raster/second` (`identity-and-slot-port.patch`, applies to live in a dry run, all six files parse with rustfmt)
| File | Change |
|---|---|
| `🔌️plugin/🧵️retained-command/🔄️full-operation` | `with_turn_identity`: own receipt under the turn's Work |
| `🔌️plugin/⚛️reactor/🔄️turn/🌀️poll-kernel-turn` | the whole turn lends its Work to the forwarded identity |
| `🔌️plugin/🧵️instance/🔌️plugin-app-impl` | load `Ready` and backbone tick author under `with_turn_identity`; a failed load releases its slot |
| `🔌️plugin/🧵️instance/🧷️command-routes/…/🗃️archive-merge` | merge authors under `with_turn_identity`; identity parameter gone |
| `🔌️plugin/🧪️testing/…/🎟️fixture-dispatch-steps-and-document-loading` | the shared load laws poll with `bare_identity()` |
| `🌿️vcs/…/🪪️entity-identity/🧪️testing` | `bare_identity()` |

`turn-identity-work.patch`'s exchange hunk is obsolete: live never had the exchange wrapper it removes.

## Other guest entry points (by reading)
| Path | Verdict |
|---|---|
| command exchange, intents, responses, task resumes, openings, restored loads, cold pairs, typed publication | inside `poll_kernel_turn`, covered by the turn lender |
| `codec.apply-ops` (no turn) | `artifact_app_apply_ops` ignores the identity: nothing to lend |
| `ingest_operations_text` | `plugin_ingest_operations_text` has no caller: unreachable |
| `checkpoint::restore` | `restore_now` builds its own identity without a lender, natively and in the browser alike, so not browser-only; instance creation passes it to `with_registry`. No turn exists to lend from. The contract-part-4 checkpoint law calls `restore_now` and decides whether creation authors |
| save, export (`document_pack`/`document_pair`) | take no identity |

## Merge on the proven base (17:15)
`~/.l/l2n/resolved` and `live-wins-plugin.txt` (12 entries) are final for this area. The unbacked removals in `removals.txt` under plugin (7 files) are deliberate l2n rewrites. The first, unproven base would have reverted other workers' live work.

- Keep `resolved/…/📬️typed-operation-unit`: its reconstructed base still holds the rebasable-publication block that live never had, so a clean three-way drops that feature. Other "reversed N patch" bases deserve the same check.
- `🎮️command/🎟️typed` and `🚦️actions` keep l2n's `abandon()` beside live's `settle_refusal`.
- `📨️event-dispatch` is live-wins.

### Obsolete or equivalent in live
| l2n change | Reason |
|---|---|
| `print_document_save`, its callers and law | live has `print_document_pair_sealed`, `saved_pair`, `document_pair` |
| hydration receiving pages and `retired_turns` | live has its own batched receiving, `retired`, `retirement_unfunded`, `awaits_new_turn` |
| load stall clock and history limits | older than live's stall credit and `HistoryReadLimits::DOCUMENT` |
| plugin-exchange hunks | would remove live's contained refusals |
| operation cancel comparing `generation` | live compares `admission_generation`; the detailed message is ported |
| `SEMIO_WASM_OPT=0` skip in browser-bundle commands | live has it |

### Ported
Turn and load identity, rebasable publication, intent/response admission order, undo of an unpublished import, `actor_person`, two missing birth fields, 64 KiB receiving and record batches, 1 KiB operation fragments, `refuse_unfundable`, multi-step worker turns, bulk retirement pages, paged-parent idle law, abandoned commands.

## Patches for live
| Patch | Content | State |
|---|---|---|
| `identity-and-slot-port.patch` | identity fixes and slot release | applied to live by a2067b8d1169e99e1, not yet compiled |
| `slot-release-law.patch` | refused and cancelled loads leave the slot free | dry run, parses, not compiled |
| `checkpoint-restore-work-lender.patch` | `restore_now` lends Work to its own identity | dry run, parses, not compiled |
| `host-releases-abandoned-load.patch` | the TypeScript host releases a load it gave up on | dry run, `bun test` 4/4 |
| `browser-bundle-clock-and-byte-lists.patch` | clock shortcut and `list<u8>` copies | dry run, `bun test` 7/7; the same content is in the l2n candidate (`other.txt`) |

`failed-load-releases-slot.patch` is a subset of the first one against the l2n `resolved/` file; do not apply it to live.

## Open
- Compile errors from a2067b8d1169e99e1.
- `checkpoint::restore` law (contract part 4) is the guard for the restore lender; it has not run.

## Tests to run
1. `cargo check` of the plugin instance, instance commands, reactor core, reactor turn and retained-command crates.
2. Plugin framework laws: document load (bare identity), folder reload route (new slot law), checkpoint (contract part 4).
3. Raster Demo load sweep.
4. In the browser: load the Demo, load a second document, edit, reload.
