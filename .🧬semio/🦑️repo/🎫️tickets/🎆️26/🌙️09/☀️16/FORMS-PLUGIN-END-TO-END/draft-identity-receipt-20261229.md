# Pending input identity and durable acknowledgment

## Actual identity

The InputView pending key is JSON of the persistent local-document key, window ID, DOM scope, and node key. The persistent key is JSON of plugin ID, app ID, and runtime key. Open-document assigns the local runtime key from the document ID; a shared document uses the space ID and document ID. Distinct local document IDs, or distinct shared space/document pairs, therefore produce distinct keys with the same plugin, app, window and field. The key is unavailable until an owner attaches.

The logged-in identity is used when resolving opening bindings, but it is not included in the persistent key. The session and client instance IDs are intentionally excluded from that key. The browser handover journal is in origin-wide localStorage. Thus two people using the same origin and same document, window, scope and field have the same pending key; there is no source-level account separation. A different-base take also deletes the entry before checking its base. The owner and window bindings need an account-qualified, stable identity contract before recovery is safe across sign-in changes.

Relevant source: Interpreter/input-views lines 358–371; Interpreter/local-document-owner lines 41–44; ShellHost/open-document lines 47–60; Interpreter/pending-inputs take and journalOf. Kept window config captures are also keyed by the runtime document and do not add a person.

## Existing receipts

InputCommitLane serializes a live owner, waits for an applied native operation receipt and the matching retained publication revision. This establishes ordering and publication, not durable storage. Forms setTryValue first queues memory work and dispatches a later setTryValueStep; the latter emits window-config changes. A receipt for the first operation cannot prove the continuation was saved.

Window configs use a separate semio-window-configs IndexedDB shelf. Its put promise resolves at transaction completion, which is the earliest observed committed shelf-write boundary. But createKeptWindowConfigs.touch returns void, coalesces captures, silently catches errors, and does not expose a receipt linking a specific window mutation, input ID, revision or value to the committed pack. The IndexedDB write uses the browser default durability. A later captured pack can also replace a prior pack. Consequently no existing receipt available to the pending-input journal proves that its recovered value is durably represented for the same owner. Deleting at take loses it on a second interruption. The document archive/browser actor checkpoint is a distinct storage path and cannot establish persistence of this separate config shelf.

The blocked seam is from the exact continuation/window-config publication and stable person/document/window/field identity to an owner-qualified completion of a shelf transaction whose captured pack includes that publication. A usable acknowledgment must bind that provenance to an exact pending input generation, reject stale owners and superseded values, report refusal, and only remove the matching journal entry after the transaction completes. The localStorage handover itself is not a crash-durable event journal.

## Neutral cases for the future contract

1. Two documents: owners A and B have the same person, app, window and field, but document IDs A and B. A types apple; B types berry. Reloading each must recover only its own value.
2. Two people: owners A and B have the same document, app, window, field and initial published value, but different authenticated identities. A types apple and hides. B must neither read nor delete A’s pending value; returning as A must recover apple. Repeat with a different published base for B, which currently deletes the shared entry.
3. Two reloads before acknowledgment: A types apple, hides, reloads and begins recovery, then reloads again before the exact shelf write commits. The second reload must still recover apple. A failed or aborted shelf transaction must not consume it.
4. Superseding input: after recovering apple, A changes the same field to apricot before the older persistence receipt arrives. That receipt must not erase apricot; only the matching committed generation may clear it.
5. Completed save: once the exact owned window pack containing apricot commits, a reload must restore apricot from the shelf and not replay an older pending edit.

These are specification cases only; no tests or product changes were made in this follow-up.

## Isolated two-reload diagnostic

The language-neutral draft-two-reloads.json scenario and draft-two-reloads.ts diagnostic exercise the actual pending-input owner against an in-memory Storage port. A first page hands over Momo; a second page takes it and is interrupted immediately, before any durable window write or follow-up state effect; a third page attempts recovery. An independent Ajv schema requires Momo on both reloads. Run 20261229T125612227Z-1370-er2pl4 observed [Momo, null], and Ajv rejected it. The diagnostic exits successfully only to report this currently reproduced known defect; it is not a passing durability regression. It deliberately tests one scoped synthetic owner and does not prove browser reload scheduling, account isolation, or an IndexedDB receipt.

No safe acknowledgment is exposed by the window-config shelf: operation publication can precede its asynchronous capture and transaction, and no completion is correlated to the recovered generation. A product fix requires the owner-qualified receipt and stable person/document envelope described above, then an executable regression should require the neutral expected result rather than the current known-loss result. No timeout or retries establish the missing causal proof.

## Candidate acknowledgment contract

The typed continuation already carries an operation ID and an exact window/document lease, but start coalesces queued edits by question and a continuation can drain multiple edits. The initial operation receipt therefore does not identify which draft generations the later window publication contains. The shelf stores opaque captured packs and its touch method returns no receipt. Neither arrival order nor matching a displayed value proves inclusion.

The minimal cross-owner contract needs a stable account or anonymous-profile, document, app, window-kind, window, field envelope and a durable non-repeating generation. The guest must propagate the generation through the queued work, including coalescing and drain, and attach the exact covered generations to the resulting window publication. The shelf capture must bind that native evidence and exact owner/pack to the particular transaction that stores the pack, then expose a receipt only on successful transaction completion. A journal acknowledgment must compare the complete envelope and current generation before deletion. An earlier receipt cannot clear a later edit, and a failed, canceled, uncaptured, wrong-owner or superseded write must not acknowledge. For crash durability, the pending journal and its generation high-water mark also need durable writes; the current localStorage pagehide path cannot provide a fully transactional IndexedDB contract.

The executable candidate draft-receipt-contract.ts and neutral draft-receipt-contract.json encode six ordering cases against an in-memory reference reducer; Ajv independently validates each expected observation. Run 20261229T130123127Z-12797-0jeqr1 passed all six. This validates only the proposed contract model, not the live implementation, and assumes capture evidence was produced by the native owner rather than inferred from text. The persisted two-reload diagnostic above still reproduces data loss in the current owner.

A safe implementation crosses the native typed operation, window-config publication and browser shelf APIs and requires an authenticated stable identity and exact mutation provenance that are not exposed today. No product files were changed for this candidate; it is not safe to retrofit an acknowledgment using only the currently exposed native operation result or the existing void touch call.

## Window shelf cache admission

The existing window shelf cached a captured pack before its put transaction completed. If the put failed, an identical later changed capture compared equal to this uncommitted cache and skipped the write. A production-owner red probe before the change observed one failed write attempt and no saved pack: 20261229T131957781Z-56255-3elh4k. The shelf now remembers the pack only after put resolves. Neutral fixture failed-capture.json covers a first capture and replacement of a previously committed capture; the Vitest regression checks a fresh owner can restore the retried value and Ajv independently validates the output.

The light production-owner diagnostic window-capture-retry.ts passed both fixture cases with two attempts and a fresh restored Momo, run 20261229T132026953Z-57413-ssmy38. It uses an explicit queue barrier and in-memory shelf rather than timing; the full Vitest suite has not been run while the coordinated build is pending. This change only allows an identical later capture to retry after an abort. It does not schedule an automatic retry, surface transaction failure, correlate any input generation, or solve the two-reload loss.

## Interrupted read fixed

The old owner removed the persisted entry at the first successful recovery read. The focused case was changed to require both observations, and failed on the exact old owner with `["Momo", null]` (20261229T131958530Z-56280-ii7tkr). The handover now offers each valid stored generation once within a page and leaves the stored entry available for a fresh page. The same neutral case and independent Ajv oracle now observe `["Momo", "Momo"]` (20261229T132038228Z-57873-uznv59, reconfirmed 20261229T132339807Z-65892-njy7pj). A separate case with the recovered value already published consumes the journal without retyping the value.

Five neutral malformed-journal variants previously either threw or applied a corrupted value (20261229T132207564Z-61639-w61cl2). Shape checks now reject invalid stored records and permit a normal draft afterwards. The five current renderer files pass all 61 tests, including malformed entries, repeat recovery, text and textarea events, ranking, local times and image shrinking (20261229T132227431Z-62743-kwr59a).

The browser journey now reopens an unfinished answer twice for each of English and German (case discovery 20261229T132135367Z-60401-13vz16). It needs a newly packaged build. This repair closes the destructive-read window. The separate postpublication retention timer and the need for a durable owner-qualified write receipt remain.

## Shelf suite and principal integration trace

The full focused window-config shelf suite passed 15 of 15 using the ticket shelf-vitest.config.ts with one worker, run 20261229T132418978Z-67556-8nmu7b. The initially managed test-file request 20261229T132100445Z-58774-t1rxi7 was canceled after waiting at the capacity gate; it did not execute.

The shell retains identity.userId, verifiedSessionAuthority.userId, identityResolution and identityRef in identity-and-directory-state. Signed-in is only reached when identity and confirmed authority user IDs match. Local-only means no hub configured, so a browser profile can be called a device-local principal, not a verified person. Signed-out, pending and hub-unavailable do not establish a confirmed person. The shell session ID is a shared device-pool resource and is not a person identity.

A principal qualifier cannot safely be added only to document-transfer-ref: the same registry is independently acquired by document-transfer-tabs/scope captureRevision, backbone-worker/document-event-messages and identity-document-ports/hub-port-and-document-backbone source ingestion, and is retired by shell-uri-documents/close-document. Its owners also back input commit lanes, text-editor draft continuity, local-source revision barriers and canvas presence. A new registry key only in the UI would split owners and bypass retirement; mutating an existing owner principal would leave previously issued in-flight work active across an account change. Safe integration requires one stable principal authority shared with every acquire, retain and retire path; an account change must retire the old immutable owner, and tests must cover source-revision and draft-continuity behavior as well as account/document isolation. No principal product changes were made in this trace.

## Scoped handover principal

A dedicated React context now carries a draft principal from the actual ShellHost authority. Local-only uses an explicit local browser profile; signed-in requires matching identity and verified user IDs and uses the canonical hub origin plus user ID. Pending, signed-out, hub-unavailable, invalid hub and mismatched authority resolve to null. The pending handover key now includes that principal along with the existing document/window/field envelope. The shared transient registry, native target and owner lanes are unchanged. InputView uses a separate principal-qualified draft scope and cancels/removes its old retained draft on a scope change.

The neutral draft-principal JSON fixture covers canonicalization, cross-account, cross-hub, cross-document and unresolved states; Bun/Ajv selector test passed 20261229T132746582Z-76403-jp3cuj. The focused real InputView suite passed 6 of 6, including account change and A-to-B-to-A queued work, run 20261229T133050953Z-85351-haip7u. Bun syntax-transpiled the four changed files, run 20261229T133111043Z-86236-aurg0x. Targeted typecheck 20261229T133013261Z-83644-2nxm5o was canceled while waiting for capacity and did not execute; shell build and real browser behavior remain unverified.

This scopes only the local handover key, not the separate window-config shelf, which is still keyed by document runtime and can contain prior answers. Its per-person ownership and causal durable acknowledgment remain unresolved; the principal change is not a claim of overall cross-person privacy or crash durability. Local-profile is intentionally shared by people using the same browser profile.
