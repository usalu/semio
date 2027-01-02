# Browser paint receipts

The ticket-local registry records the applied patch owner, receipt and revision, then only exposes a worker-confirmed receipt for the exact mount supplied by the caller. A newer applied patch invalidates the previous confirmation. Its tests cover receipt, owner, mount and late-patch mismatches and compare the identity predicate against SQLite.

This is a tested building block only. The worker response, wire parser, Shell message handling and renderer lookup have not been staged or connected. The caller must pass the currently confirmed mount and owner; the registry itself cannot establish current ownership.
