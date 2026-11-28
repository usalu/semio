# PDF history persistence on November 28

The PDF 1.7 sweep ran against the repaired JavaScript host on port 6261 with the staged November 27 guest. Normal Open and Save were exercised separately. These history results describe the staged guest.

| Browser case | Observed |
| --- | --- |
| Finalize as New alternative | The new title appeared in the UI. Three Save attempts yielded no file. Between attempts, the old store was in `RetiringCommittedStore` with zero progress for more than 518,000 polls. |
| Finalize as Overwrite | The new title appeared in the UI. The same stalled store retirement exceeded 721,000 polls and Save yielded no file. |
| Finalize then Back | The second Save produced a 591-byte PDF. Open and both readers returned the old title. No console faults were recorded. |
| Revert to Command | The menu action refused with `selected original birth must run before the general retirement effect`. The second text remained present and Save refused with the same error. |
| Edit an operation after opening a fixture | The two-page file opened and showed the subsequently authored document-info mutation. Clicking its history Edit row emitted `timeTravel.unknown-mutation` and displayed no input editor. This lookup issue remains separate from finalization. |

The earlier finalize diagnosis was `actor-document-control.data-before-receipt`. The browser did not emit that error in this pass. The repository-managed document-port control-turn suite passed all nine cases, including the one that routes announced history frames after the bind receipt.

## Finalize source change

The structural store disposer had already completed when it repeatedly quoted 2,320 release bytes against a grant of 1,048,576. The quote matches the wasm snapshot-reader registry Arc frame. The registry custody close awaits a unique alias. The usual time-travel effects and replay transitions retire previews on stage changes. Asynchronous finalization skipped that settlement while publishing the inactive session. Its hidden review head therefore retained an alias to the displaced store's registry.

Successful asynchronous finalization now settles the typed preview owners for `Inactive` before publishing that session stage. The same bounded retirement queue used by the regular exit path receives the review snapshot and relinquishes its registry alias. A refreshed guest is still needed to verify New alternative and Overwrite after this source change.

## Revert source change

The native history command sent its report ticket through a generic close effect. That effect could refill failure storage, but had no reference to the erased child whose own original birth had been selected. The command now uses the ticket-aware retirement helper. Finished replay publication, native command cleanup, and streamed abort pass the selected residual ticket to the same original-decoder birth routine before running their general close effect. The result exposes that child only after its outputs have transferred to the residual owner.

The new native regression exercises an unfunded turn followed by the selected child birth. The repository-managed replay-cancellation suite also passed its existing SQLite oracle. The native command build and replay regression are pending repository capacity. The staged guest predates these changes, so the failing browser rows record the reproductions.

## Opened-document mutation lookup

A second browser run captured the worker command after loading the same two-page fixture. Both the title edit and History Edit reached `stdio-pdf#2`. Decoding the exact History Edit command produced `historyEditBegin` with `mutationId: "edit-b09be367f2faa353"`, the same identity the panel displayed, and `windowId: "pdf.thumbnails"`. The guest returned `timeTravel.unknown-mutation`. This rules out app instance selection and argument loss before entering the guest. The current sources show the panel walking the applied edit's operations while the edit route requires its mutation-position index to agree with the visible cursor. The shared standalone and grouped publication path recorded the serialized edit content digest in the mutation-position tuple. Lookup compares that tuple with the edit identity digest, which publication already computes for its adjacent edit index. The mutation index now uses the same identity digest. The focused native original-batch law now publishes one real operation and verifies that its displayed history identity resolves to the original edit, position and operation index. The initial PDF snapshot test crate exceeded its crate admission limit (309,810 of 262,144 bytes). The broader Store test bin compiled the Store before failing on 70 existing stale retained-clone fixture errors. The focused test uses the smaller original-batch custody crate. Its first run exposed a fixture issue: the helper replaced the Work issuer on each turn, invalidating the retained quote. The fixture now keeps one original job caller and decoder and drives the production receiving protocol. The native retry is compiling. The browser probe still needs a guest built after the fix.

`sweep-views-history.ts` now requires a successful Open after Save and the expected reopened title or text. It retains the independent PyMuPDF and pypdf checks on downloaded bytes. The `history-opened` browser step waits for the title editor and verifies the input holds the authored title. A dedicated run against the November 27 guest failed with `timeTravel.unknown-mutation` after the successful two-page Open. The new-document control opened the title editor and found the expected title value on the same guest. The repository typecheck passed for this sweep. The repository limits check passed for the Store metadata change and its focused native test file. The Wasm build reached PDF shard code generation after compiling the changed Store and history libraries. A compiler SIGTERM interrupted that build before staging.

## History controls

The English and German browser filter steps each passed on the staged guest. Only Mutations kept the title command and hid the panel command. Without Mutations hid the title command and returned the panel command. All returned both rows. The English and German withdrawal steps each passed by observing the original title after accepting a withdrawal, the authored title after Restore, its removal after a second withdrawal, and its return after Exit. Acceptance runs these four cases and maps the evidence to the corresponding public actions.

The broader time-travel retirement suite hit an invalid UTF-8 capture on the remote runner. Direct execution produced 16 passes and seven source assertions that expected older constructor, cleanup, and test fixtures. Its relevant inactive member and displaced snapshot checks passed.
