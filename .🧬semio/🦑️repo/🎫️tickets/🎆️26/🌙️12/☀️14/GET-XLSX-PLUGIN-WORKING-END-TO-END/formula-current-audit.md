# Current formula audit

Inspected live lookup, scalar numeric and date/time evaluators. No independently confirmed narrow high-impact defect was established in this pass. The local virtualenv has openpyxl but no formula engine, and this host has no soffice; openpyxl does not evaluate formulas. Existing sparse-lookup and rounding neutral fixtures are present, so an unverified disagreement must not be reported as a failing formula.

One test candidate for follow-up is ROUND of a finite value whose rounded result overflows: the ROUND arm in calculation/🦀️.rs returns Val::Num directly while ROUNDUP and ROUNDDOWN use finite(), and decimal_round can return infinity. Verify accepted spreadsheet input bounds and expected Excel/LibreOffice #NUM before changing the implementation. This is an edge case, not the requested confirmed high-impact reproduction. No application edits or build were made.

## LibreOffice follow-up

formula-edge-lo-oracle.py generates and recalculates the cases with LibreOffice via the existing managed Node/Python wrapper. For digits -308: ROUND and ROUNDUP of ±1.7E308 preserve the input; ROUNDDOWN gives ±1E308. ROUND of ±1.49E308 gives ±1E308, ROUNDUP preserves the input, ROUNDDOWN gives ±1E308. ROUND and ROUNDUP of ±8E307 give ±1E308 and ROUNDDOWN gives zero. ROUND(1E308,308) gives 1E308. Current decimal_round mathematically constructs 2E308 for the positive overflowing rounding cases, which parses to infinity; ROUND returns it directly and ROUNDUP passes it to finite. This comparison describes LibreOffice, not verified Excel behavior.

LibreOffice returns 0 for exact VLOOKUP and INDEX targeting a physically empty result, #N/A for MATCH(0, empty range, 0), and the last result for reverse XLOOKUP across an error. Current source converts an empty final value to numeric zero, skips sparse empty lookup cells, and scans reverse entries past errors, consistent with those observations; full evaluator execution was not run.

An isolated Rust source extraction was prepared, but repo tools exec rustc entered the 3584 MB managed Cargo queue; the new probe was cancelled, leaving the existing release requests untouched. No application source was changed.

The shared decimal rounding implementation now retains the original finite value whenever the rounded decimal magnitude exceeds the numeric range. ROUND also checks finiteness at its normal workbook entry point as the preview and directional rounding already did. Representable results and signed zero retain their existing calculation. This matches the measured LibreOffice boundary behavior; Excel was not used as an oracle.

The actual Rust decimal implementation failed before the change with ROUND(1.7E308,-308) producing positive infinity in 20261227T140822888Z-18641-nks9of. It then passed all 19 neutral boundary cases and the deterministic representable rounding regression in 20261227T140847927Z-21797-1cnsd6. The runtime entry point remains covered by the queued integrated calculation work.
