# Swiss quotations in the browser

## Request and reply

Choose CRBX or E1S in Export. To invite bids, omit prices and use Save request and download. Keep the saved request in that browser profile. A contractor can open the bill, enter prices, select the Swiss bid format and export a reply. Export requires confirmation when any position has a zero price. An intentional zero and an unanswered item have different meanings. See [wire fields and vendor documentation](sia-offer.md).

Open Bids, select the matching saved request and load the competing replies. Use distinct filenames to identify bidders. The ranking compares net prices. Check VAT and gross totals before applying a bid. Review the price changes or download an Excel comparison. Save a comparison to retain originals and a preference in this browser profile. Choosing a preference leaves the bill unchanged. Accepting a reviewed offer records a revision.

## Verification

The fixtures for offer writing, reply matching and request comparison cover 15 tests. Strict TypeScript checks included these tests. AJV validated request metadata. An independent ZIP library extracted the standard stream and workbook parts. A CHF example with an explicit zero and two units at 60.25 gives 120.50 net, 9.76 VAT and 130.26 gross. A regression case with two codes of 01.01 reproduced an Excel export failure. The Swiss workbook now matches positions by original ID and checks their displayed code, quantity and unit.

Chrome exercised both offer formats, original retrieval, preference persistence, the workbook and applying a zero price after reload. The focused Firefox and system WebKit scripts imported a CHF tender, exported a CRBX quotation, loaded it in Bids and reached review. The scripts wait for editor startup before dispatching the file event.

## Limits

These quotation workflows run in the browser. Standalone CRBX and E1S quotations support CHF with one effective VAT rate. For multiple rates see [Swiss set quotations](sia-set-quotations.md). A matching price file does not establish supplier identity, validate every attached document or establish CRB certification. Strict request checking can reject changed exporter records. See [matching rules](sia-bid-verification.md). Verify real trading-partner files before deployment. Tests ran on macOS. This run used the local tool fallback after repository infrastructure errors.
