# Swiss quotation verification

The matcher reads the standard records in CRBX, E1S and supported legacy 01S replies. A retained request lets it compare the original tender records directly, allowing bidder prices, VAT and the corresponding trailer record count to change. Without retained bytes, the matcher checks the imported position fields or the standard projection generated from the native tender. It transfers each signed status A price, including an explicit zero, by its coded position. The result retains the original position IDs, codes and project metadata.

The matcher rejects missing and duplicate quantity records, planner prices, blank prices, unsupported calculations and mixed VAT rates. It checks the standard stream and does not compare the contents of unreferenced CRBX attachment files. Bids with unsupported record shapes require clarification before comparison.

All 25 focused quotation, offer export and SIA codec tests passed. The fixture verifies exact net, VAT and gross cents and uses fflate to package an independent CRBX copy. The cross-container tests reopen an unpriced E1S or CRBX invitation, prepare the reply and compare it with the original retained request. Strict TypeScript checks passed for the app, worker, matcher and matcher test.
