# Tender bid VAT

The browser accepts checked mixed-rate GAEB X84 and ÖNORM Angebots-LV replies. Choose **Export → Create bid** to review rates and download a bid. **Bids** compares returned files by net price. The gross column lists the effective rates, and the per-position comparison shows each rate beside its unit price. Review shows the estimate and offer by rate. A rate-only change is visible even if the price and quantity are identical. Confirming applies verified prices and taxes together. Undo restores the previous document.

## Transfer rules

- An invitation still omits pricing and VAT. A saved request records the associated source revision and verifies the exact issued copy before transfer.
- A zero project rate with no overrides is treated as unspecified for matching offers. When a bid declares rates, its first priced position supplies the default and different rates are assigned to individual positions. To require a zero rate explicitly, set zero on the applicable positions.
- A nonzero source rate or explicit item rate constrains matching. If a checked bid declares rates they must agree on every matched position. An estimate with explicit overrides keeps their identity and requires verifiable bid VAT. Changes to the source tax schedule after issuance invalidate that saved transfer.
- Request matching uses the verified exported position order to project prescribed rates to the issued codes. Native bid matching checks codes, quantities when supplied, units and applicable commercial evidence. Verified prices and tax fields are transferred to the original rows. Other fields and identifiers remain untouched.
- Ordinary bid exchange cannot express every contract. Unsupported discounts, inconsistent totals, ambiguous allocations and other incompatible terms require source review. No prices are transferred when the checks fail. Native host file editors retain their previously documented profiles. Bid comparison and transfer run in the browser.

## Evidence

The [initial audit](bid-vat-audit.md) identified the original limitations. See [X84 validation](gaeb-bid-vat.md), [ONLV validation](onorm-bid-vat.md) and [Excel validation](bid-vat-report.md) for codec and independent verification details.

The neutral fixture in `🧪️tests/position-vat.json` has EUR 27.13 net and EUR 28.94 gross over 20%, 5% and exempt positions. The four issued VAT checks cover both formats, both direct and archived transfer, unused defaults, explicit zero, unmatched rates and changed source revisions. Decimal.js also verified signed price variances that require more than the JavaScript safe integer range in cents.

At 390 × 844 in Chrome the two bid forms and the review dialog each fit within a 356 pixel content width. The mobile check created both offers, compared them, applied the X84 and verified the resulting gross amount. Desktop automation also checks a tax-only ONLV transfer after saving and reopening a local comparison, the rate allocation worksheet, the exact downloaded Tendering document and accessibility rules. See the [release record](verification.md) for staged browser checks and file hashes.

A second arithmetic check used the files downloaded directly by the staged mobile test. Python's XML parser and Decimal calculations matched all five quantities, unit prices, line totals and effective rates. Each file had the expected three allocations and EUR 28.94 gross. From the Tender package directory, run [the mobile flow](test-bid-vat-mobile.mjs) with arguments `x84 onlv` and then [the independent check](verify-staged-bids.py). The mobile flow uses ROOT for the semio root and T for this ticket. Its temporary screenshots and downloads belong in the ticket's generated directory.
