# Verified Funded Child Settlement

Restored the g1-m04 mounted completion settlement and the matching retirement owner delta. It requires the original cleanup owner and child request, recoverable committed or retiring phase, accepted physical cleanup and descriptor closure, and the mounted backend verifier. Verification is repeated through the existing journal append executor before append and under the descriptor; a refusal leaves the parent charge unsettled.

The existing language-neutral journal fixture and independent Python append oracle passed all 11 tests (38 assertions), including failure without append, descriptor race and retry re-verification. Corrected its stale successful-case count from one verification to two, reflecting the actual pre-append and descriptor checks. Direct platform import and ordinary public repo light tool both succeeded. No installer or Cargo was launched.
