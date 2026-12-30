# DWG static-site registration recovery

The 70784 launcher preflight encountered a missing top-level dwg registration in the live static-site sites JSON. The existing dwg-pages.test.ts reproduced the failure (20261228T053413255Z-80029-kbyhno: 0 pass, 1 fail, schema input undefined). The previous file owner confirmed its claim was released and was not editing this file.

The DWG-only JSON hunk was restored from captured source cut 72665adf448a. The edit verified the restored entry matches the captured object and that all six existing live registrations retain their values. No other site entry was rewritten. Focused test 20261228T053451292Z-81551-bqkocp passed 1 test with 22 assertions. This validates the registration contract, not the release package or browser proof.
