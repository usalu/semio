# Standalone invitation JSON in native Tender

The shared invitation fixture verifies that the native codec preserves `unpriced: true`, omits the field for an estimate, and rejects explicit false, null, other types, nonzero prices, project VAT, item VAT overrides, and commercial warnings.

Position and project operations preserve the marker while the result carries quantities and descriptions only. Pricing an item, assigning an item VAT override, or setting nonzero project VAT moves the document into estimate mode. A source edit can remove the marker to start an estimate with zero prices. A source replacement containing both the marker and pricing fails validation.

Applying a verified GAEB, ÖNORM, or SIA bid moves the invitation into estimate mode, including when a verified bid quotes zero. The native preview labels the invitation in English and German and shows its quantities without price or tax amounts.

GAEB X83 and ÖNORM Ausschreibungs-LV initialize the marker after restoring exchange companions, provided the projection has no pricing or commercial warnings. Zero-valued X80, X81, X82 and ÖNORM estimates stay estimates. The native copy-to-invitation command marks its isolated export copy. Editing an imported invitation into an estimate requires preserving the edit in Tendering or exporting a separate estimate.

Standalone CRBX carries the marker in its validated Tender companion. Verified quantity edits in the E1S member preserve the invitation. Explicit `A` or `F` price status in a G6 record clears the marker even for zero-priced items, while reconciliation preserves native metadata and retained wire records. Plain E1S and VAT-set parts use their existing projections.

Run `check-invitation-native.sh` with the repository root and `tendering`, `gaeb`, `onorm`, `sia`, or `hub` to verify the relevant suite against the shared build target.

Verification passed with 11 Tendering tests, 22 GAEB tests, 17 ÖNORM tests, 31 SIA tests, and 37 native hub component tests. The Rust suites include the shared JSON fixture, clean and warned exchange requests, explicit zero estimates, verified bids, source edits, and native preview rendering.

The standalone SIA suite passed all 32 tests after adding CRBX invitation reconciliation. The shared invitation fixture verifies quantity-only edits, explicit zero `A` and `F` prices, a nonzero price, and revision saves that retain both native identity and the external G6 record.
