# 🪪️ "original work requires its original caller loan" at the end of a load (read on l1, 2026-12-24)

**Seen:** raster-colour, p6, diagnostics on: the Demo load failed with `module.vcs: native encoding refused: original work requires its original caller loan` (`raster-colour-p6-demo-diagnostics.md`).

**By reading:** the reactor's identity authority is *forwarded* and holds no Work loan of its own. Transaction commands and time travel check `needs_forwarded_work_lender()` and wrap the call in `with_forwarded_identity_work`. `poll_document_archive_load` does not: when the load is `Ready` it calls `initialize_document_interaction(identity, true)`, which may persist an interaction write and mint an identity. The merge path (`follow_derivable_children`) has the same gap. Every test polls with a local identity (`fixture_identity()`), so none could see it.

**Confidence:** it is the only use of the identity on the load's poll, and the text matches. Not reproduced. It is a different failure from the 30 s stall, which stays unexplained.

**Patches (l1 and r6, not compiled):**
- `load-ready-identity-work.patch`: lends the turn's Work at both places.
- `demo-load-forwarded-identity-law.patch`: the command-door sweep polls with a forwarded identity, as the reactor does. Apply it first to see it fail, then the fix. It only fails if the Demo's Ready really persists a write.

## Second round: the shard's identity has no lender (FEM's notes of 2026-12-10)
My first fix lent Work only to a *forwarded* identity; a bare native one would still be refused. Both `load-ready-identity-work.patch` and the forwarded law are superseded by:
- `document-load-caller-loan.patch`: `with_turn_identity` admits an own receipt under the turn's Work (FEM's correction) for the load's `Ready`, the archive merge and the remote-sync tick (`tick_backbone`).
- `demo-load-bare-identity-law.patch`: the sweeps poll with `bare_identity()`; the shared law helpers `settle_document_archive_load_observed` and `plugin_poll_document_load` now always poll with it, so **every plugin's native load law** meets what the guest meets. That is the guard. Expect other plugins' laws to turn red where they were wrong in the browser.

**Not checked (same hand-over of the identity, path unknown to me):** `ingest_operations_text` (has no context to lend from, so not fixed), and the authoring calls in config-followers, members transactions and action-dispatch, typed-operation publication, ingress, dispatch emit and reserved routes. Transaction commands and time travel lend only to a forwarded identity. Save, undo, export and import were not traced.

**A stronger guard (proposal):** no constructor of `EntityIdentityAuthority` without a lender, so the type cannot express the refused state. It touches every host and test; not done here.

**The receipt fault (7 of 15):** no evidence of a common root. The refused encoding here is in the status poll, which is not a lifecycle child and returns an error, not a receipt.

**The ~1 GB capacity in colour's lines:** `wanted` equals `existing` (the credit the receiving scope holds) and shrinks as it is used; it is a ceiling near 2^30, not an allocation.

## Third round: the whole exchange, the receipt fault, the standstill
`exchange-identity-work.patch` (l1, r6; not compiled): `plugin_exchange` lends the turn's Work to a forwarded identity for the whole exchange, so every command arm and the finishing pass can author; colour's two per-arm branches become redundant and are removed.

| Path | Verdict by reading |
|---|---|
| `ApplyEnvelopes` | `ingest_operations` does not use the handed identity; what follows it (backbone tick, time travel) is covered by the caller-loan patch and by its own lending |
| `ConfigCommand`, `MediaOut` (every natural-file export port goes through it), `LoadChildren`, `ReadDocumentIdentity` | authored through the handed identity; covered by the exchange lender |
| transaction commands, time travel, typed publication | already lend or admit their own receipt |
| `ingest_operations_text`, `plugin_artifact_apply_ops` (guest exports without an exchange) | not covered, not traced |
| checkpoint export and restore after reload | not traced |
| space join (`attach_backbone`) | takes no identity |

**Receipt fault (7 of 15):** the only caller of `initialize_document_interaction` is the status poll of a whole-document load, so a start without a load never reaches it, and the poll's refusal answers as an app error frame, not through a lifecycle receipt. The message does arise when a failure carries less progress than was already posted (`original_lifecycle_unposted`), but nothing ties the two. **Not the same correction.**

**The 30 s standstill:** not this failure with a lost message. Its text named `phase=HydrateParent` and was raised by the guest's own stall clock while the load was still running; the identity refusal happens after the load is `Ready`. Closed until it appears again; `paged-receiver-idle.patch` would name the step.

## Fourth round: which paths really run unlent
Every guest entry point gets the forwarded identity (`with_actor_operation_authority`). Besides the plugin exchange, the turn hands it to intents, responses, task resumes, instance openings, restored document loads and cold pairs, which the exchange lender does not reach.
`turn-identity-work.patch` (l1, r6; not compiled) lends at `poll_kernel_turn` and **replaces** `exchange-identity-work.patch` (already in both trees).

| Path | In the browser | Proven by p6 |
|---|---|---|
| `ApplyEnvelopes` | `ingest_operations` does not use the identity; cold pairs and backbone follow-ups do, covered by the turn lender and the caller-loan patch | no (no second user) |
| `ingest_operations_text` | no caller: unreachable | — |
| transactions | lend already | not exercised |
| dispatch emit from a typed command | lends or admits its own receipt | brush: yes |
| dispatch emit from intents, responses, task resumes | handed identity; was unlent if it authors | no |
| reserved routes | admit their own receipts | undo: yes |
| `MediaOut` | natural-file encoding shows no authoring through the identity; covered anyway by the turn lender | PNG export worked, not known whether through `MediaOut` |
| apply-ops component export (no turn) | cannot be lent; not traced | no |
