# 🏔️ Record the peak of unadmitted test programs (NOT RUN YET)

Step 1 of the learned-peak start; no claim changes. Apply AFTER the claim-growth fix (order set by the coordinator).

The warden follows each `test` root it would claim, and when its pid and start time are gone from a read table records the largest tree seen under the class `unadmitted/test` in the memory-peak ledger (24 newest samples, p90).

Measurement (under a minute, after the warden runs this code): start three test programs that live longer than a warden tick, then read `readMemoryPeakEstimatesV1(<capacity directory>)`, row `scope: "unadmitted"`: `samples`, `p90Megabytes`, `reservedMegabytes`. A lower start is worth it only if `reservedMegabytes` is well below 1024. Programs shorter than a tick are not seen.

First, before this patch: run `probe-claim-growth.ts` (from the checkout root) to confirm that claim growth books nothing.
