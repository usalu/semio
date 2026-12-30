# Multi-rate Swiss invitations and quotations

## Workflow

1. Open a CHF tender and choose the SIA 451 ZIP export by VAT rate. Select Remove unit prices. This clears prices and VAT unless Keep VAT groups for bid comparison is explicitly selected.
2. Select Keep VAT groups for bid comparison and Save request and download. The invitation includes a separate CRBX bill for each effective rate. The saved copy stays in this browser profile. Check free text for prices.
3. Open the invitation in Tender, enter the offered prices and choose the SIA ZIP bid export. Confirm any zero-priced rows. Keep quantities and VAT assignments unchanged. Identify the supplier in the filename.
4. In Bids, choose the saved invitation and add complete .sia.zip replies. Compare net, tax and gross totals, inspect prices by position or download the Excel workbook. Position labels include the component filename to distinguish overlapping Swiss codes. Review the price changes before accepting an offer.

A saved comparison includes the request and original responses. Opening another saved comparison warns when the current bids or preference are unsaved. A workbook exported from a previous revision identifies that revision in its summary. Applying an earlier comparison still requires a successful recheck.

## Evidence

See [set creation](sia-set-offer.md), [per-component matching](sia-set-bid-matching.md) and [the integration review](set-bids-review.md). Tests reject changing quantities, rates, group membership and incomplete price records. The request fixture also verifies full financial redaction independently of the explicit VAT retention choice. The focused Firefox and system WebKit checks created and saved an invitation, exported a two-rate offer, selected the saved invitation, imported the reply and reached the review screen.

The full Chrome workflow verified saved comparison recovery after reload, byte-identical download of the original set, unsaved preference protection, price review and application. All 584 automated checks and five dev route checks passed. Strict compilation included the app and separate checks of the three new set suites.

Openpyxl 3.1.5 opened both localized workbooks. A separate Decimal calculation from the position quantities, requested rates and offered unit prices returned CHF 55.00 net, CHF 2.26 VAT and CHF 57.26 gross, matching the workbook. The checks verified the historical revision heading and each rate-specific file reference. Reproduction inputs are verify-set-excel.mjs and verify-set-excel.py.

A local Node check using verify-set-scale.mjs compared 10,000 rows at three rates. Invitation creation and verification took 662 ms, offer creation took 474 ms and price verification took 1,286 ms. The reopened document and totals matched across all rows. These measurements cover the codecs on this machine. They exclude browser rendering and storage.

## Limits

The outer ZIP and manifest are a Semio convention. Each member is a single-rate CRBX. A counterparty must retain the set structure and companion data or use Tender to prepare its reply. The workflow accepts at most 64 VAT rates and applies a 32 MiB set limit. For separately returned files use [the individual reply workflow](sia-reply-comparison.md). This testing does not certify external vendor compliance. Verification ran on macOS with the local tool fallback.
