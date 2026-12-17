# Cache Ledger Budget Diagnosis

The repository root is capped at 25,769,803,776 bytes (24 GiB), while its tree and collected-control areas total 28,135,391,232 bytes (26.203125 GiB), exceeding the cap by 2,365,587,456 bytes. The validation is in `💾️storage/🧾️ledger/🟦️.ts`, lines 129–131. Native and host roots remain within their caps.

Compared with retained snapshot 5b131f38a02b, the only counted change is the implementation area, increased from 512 MiB to 3 GiB; the repository cap is unchanged. The area is owned by sealed build-tool promotion, which retains the current and previous implementation snapshots. The changed policy was last modified at 08:10:24 UTC on 2026-12-17; no person or agent identity is recorded there.

The exact constraint can be restored by reallocating at least 2,365,587,456 bytes from other areas or increasing the repository cap by that amount. Restoring the previous 512 MiB area budget is the smallest single-value rollback, but could defeat the reason for the concurrent increase. Raising the cap preserves area allocations but changes the overall storage budget and requires corresponding documented budget updates. The owner should choose based on measured implementation storage.

The focused issued-child test failed before execution with this ledger refusal (snapshot b78544e2cb5f), so it did not provide a bypass. No policy files were changed in this investigation.

## Repair and verification

The repository cap is now 27 GiB (28,991,029,248 bytes), preserving the implementation area and all other area caps. The current area total is 28,135,391,232 bytes, leaving 855,638,016 bytes of declared headroom. The derived machine default and largest-remainder weights were reconciled with all current image and loose-root limits; English and German budget descriptions were updated. The documentation law now recognizes dynamic image minimums.

The live ledger owner returned the expected 27 GiB root and 3 GiB implementation area. The targeted model suite passed all three tests and 43 assertions, including its independent Python allocation oracle, against source snapshot `9c247fef2133` (run `20261217T083005381Z-41315-91mqsp`). A separately queried pre-existing sealed `repo cache status` still reported an older snapshot, so it was not treated as live verification.
