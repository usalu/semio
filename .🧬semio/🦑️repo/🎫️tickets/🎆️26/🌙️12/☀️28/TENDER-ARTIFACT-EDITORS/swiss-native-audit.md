# Swiss bid integration audit

The existing browser workflow is defined by `formats/sia-bid.ts`, `formats/sia-offer.ts`, `formats/sia-set-bid.ts` and `formats/sia-replies.ts` under the Tender plugin. The findings below describe the current code and its tests. No native picker or desktop GUI was executed in this audit.

## Single-rate bids

- `prepareSiaBid` accepts CHF bills with at least one item, no commercial warnings and no quantities, units or prices on section headings. CRBX and E1S require one effective VAT rate across all items. It emits explicit offer prices and reopens the output to verify the priced bill. Mixed VAT uses the `.sia.zip` offer set.
- `applySiaBid` accepts `.crbx`, `.e1s` and `.01s`, requires an explicit `A` price for every position including zero, rejects unsupported conditions and verifies bill identity, ordered position fields, quantities and units. It transfers offer prices and VAT while preserving the original bill's IDs and order.
- When an original invitation is supplied, normalized records and conditions must match. Without the invitation, B or X records are rejected because their original values cannot be verified. A CRBX must contain one root E1S stream with the IfA18 signature. Companion commercial warnings also prevent accepting the bid.
- `🧪️tests/sia-bid.json` contains language-neutral changes to identity, descriptions, units, quantities, explicit-price fields and conditions. `sia-bid.test.ts` exercises its rejection cases. The `sia-offer.json` fixture and associated test exercise offer preparation.

## Mixed-rate bids

- `applySiaSetBid` validates all VAT components against the original unpriced request and transfers prices only after every component is checked. `applySiaReplies` matches one separate response to each requested VAT rate and keeps the original position order, IDs and VAT allocation. Rates must each occur exactly once.
- `writeReplies` creates a `.bid.zip` with `semio-sia-replies.json` and one `vat-<rate to two decimal places>/<source name>` member for each reply. The manifest contains version, bidder and rate/name pairs. Its reader requires 1–64 unique rates, bounded member inventory, valid names and a maximum 32 MiB expanded package.
- `🧪️tests/sia-set-bid.json`, `sia-set-bid.test.ts`, `sia-reply-match.json` and `sia-reply-match.test.ts` cover zero and multiple VAT rates, explicit zero prices, independently recompressed CRBX edits, missing or duplicate rates, swapped replies, edited quantities and missing price markers. These fixtures provide useful shared cases for browser/native interoperability.

## File picker and current editor integration

- The browser host assigns the supplied comma-separated accept string directly to the HTML input. The native WGPU shell's `request_file_open_answer` splits the accept string at commas, removes leading dots and supplies the resulting list to `NativeFileDialogRequest::open`. This is source-level evidence for a filter such as `.crbx,.e1s,.01s,.sia.zip,.bid.zip`; the picker itself was not exercised here.
- The native read path handles binary files through `read_as: Some("dataUrl")`. Its other path attempts UTF-8 conversion and would refuse binary ZIP data. The file selection path enforces the declared maximum byte size.
- The existing Tender native `Reply` stream buffers up to 128 KiB, checks the entire bid in `finish`, presents a notice for review and produces at most one document mutation on apply. New Swiss actions can follow this flow and must account for the difference between the browser's larger archive limit and the native editor limit.
- The existing `FileActionSpec` list, command definitions, retained tool IDs and publication contracts all need corresponding additions for any new review or apply action. A format-aware dispatcher must distinguish CRBX, E1S, SIA sets and reply bundles using validated content or the delivered file name.
