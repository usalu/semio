# Service refusal notice alignment

The shared fault vocabulary now maps exactly `installed-service.unavailable`, `inference-proposal: exact document owner required` and `inference-proposal: authenticated authority required` to the existing actionable bilingual shared-space sentence. The immediate Error route and the central diagnostic and settled-notice routes read the same row. The service row uses the existing locale helper, preserving the combined English/German fallback for an unsupported language; other fault rows keep their existing language selection. Unknown and near-match codes continue to fall through.

The editor-feedback fixture retains g1-m21 owner, progress and outcome cases and replaces only service expectations with the current intended text and exact code set; unknown near-match and capacity cases were added. The test sets and restores `document.documentElement.lang` for the diagnostic API and the shell locale for settled notices.

Red focused probe `20261228T145946286Z-79688-iysf8j` returned the actionable immediate sentence but `technical` from the diagnostic. Green focused probe `20261228T150228785Z-87923-o6cxjj` passed the three exact codes, English/German/unsupported locales, non-Error values and unknown codes. The single-file JSDOM suite is pending a normal-pressure, no-swap-out host sample; no build was started.

At 15:08 UTC, a normal-pressure calm sample with no swap-out permitted the single-file DOM check. The ticket-local selector was made explicit from the workspace root after the first command found no files. The corrected run passed all seven tests (`20261228T150825762Z-2881-g0mhdn`).
