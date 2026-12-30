# Native Swiss quotations and local saving

## Working with bids

All ten Tender editors now include **Download SIA 451 invitation**, **Download SIA 451 bid**, **Review SIA 451 bid** and **Apply SIA 451 bid**, with corresponding German labels. Use CHF. Choose E1S for the supported standard records alone or CRBX for a single VAT rate with the project data. Choose SIA ZIP for a mixed-rate bill. An invitation clears prices and retains VAT. Bid export writes explicit prices for every position, including zero.

Review displays current and offered totals without changing the bill. Apply validates the complete response, then records one replacement in the event stream. A duplicate leaves the document unchanged. The picker accepts E1S, 01S, CRBX and ZIP files. Only the supported IfA18 records and the tested Semio set and reply manifests are accepted. A mixed quotation must cover each VAT group once. An imported original binds the comparison to its positions and conditions. An estimate can carry existing prices. A change to the requested quantities, parties or terms cannot be treated as a price-only response.

These commands create new files. Save retains the original exchange file when unchanged. Keep originals separately if they include material outside the supported records. The native host limits a file to 128 KiB. Bulk comparisons, multi-supplier ranking and assembly of a separate reply ZIP remain available on the standalone site.

## Verification on macOS

- The [shared bid declaration](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/native-bid.json) and [host checks](verify-native-profiles.py) cover English and German commands, input types, size limits and export choices. All 34 Hub tests passed with the descriptor pair installed. All three native declaration tests passed. These tests run against editor commands and the file resolver. They do not operate an installed OS file dialog.
- The [single-rate codec](swiss-price.md), [mixed-rate codec](swiss-multi.md) and [cross-runtime checks](swiss-cross.md) include all 31 SIA tests. The Hub test ran with TENDER_SWISS_BROWSER pointing at the generated browser inputs. It exercised mixed E1S and CRBX pairings, 01S, set and separate replies, counterparty VAT changes, repeated application and a missing rate. Native invitations and bids were checked with the browser codec and Python. The development catalog and refreshed receipt passed their freshness checks with 74 existing diagnostics.
- The [offline check](verify-native-swiss-offline.mjs) used installed Chrome at 390 × 844 in German. It opened each native invitation, matched the exact bid download, reviewed prices, accepted, undid, redid and immediately reloaded. It then exported and compared the persisted Tendering document for each format.

## Saving and reload

The first Chrome run reopened the state before Redo. A second check observed “Saved locally” during the pending IndexedDB transaction. Tender now starts the commit as soon as the revision, project and optional files are queued in one transaction. “Saving…” and “Speichern…” remain visible until completion, including on narrow screens. A temporary unload listener requests the browser's built-in warning while saving. The browser controls the warning and may suppress it. This cannot guarantee recovery after forced termination or a storage failure.

The shared [state fixture](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/inline.json) checks that the status and unload guard change during the actual write. [Firefox and system WebKit](verify-writing.mjs) checked the pending and committed states of an edit, Undo and Redo and read the value again after reload. The Chrome mobile check also measures whether the saving notice fits inside the viewport.

One trial forced all Chrome profiles into the long ticket path and four browser tests exceeded their teardown deadlines. With the normal browser-managed temporary profile location, both full Chrome runs, all 607 model, format and browser checks, and five route tests passed. The two clean builds agreed with all fifteen staged files. No commit, push or live deployment was performed.
