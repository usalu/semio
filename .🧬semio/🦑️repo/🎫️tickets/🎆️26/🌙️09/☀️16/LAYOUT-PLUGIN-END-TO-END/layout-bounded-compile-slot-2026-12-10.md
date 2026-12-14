# Bounded waits for a shared guest compile

The trusted catalog now checks each caller’s bound while it waits for another caller’s compile slot. The existing guest verification wait uses the same helper. Its pinned future stays in the queue across timer polls, and those polls do not extend the work progress window. A caller that gets the slot immediately takes the existing fast path. Cancelling a waiting caller releases its own request and leaves the entitled compiler running.

The repository’s pinned Tokio and pin-project-lite sources were compiled into the ticket’s disposable test output with the pinned Rust compiler. The actual bound methods and wait helper passed six cases, including normally finishing across multiple polls, expiry, cancellation and stalling while a mutex was held, and expiry concurrent with completion. The extracted production acquire method also passed a real Tokio concurrency check. The first compiler completed once, a cancelled waiter never compiled, and a third caller received the exact same Arc. The residency accounting and authority boundary types were modeled. Run 20261210T221628912Z-66914-jyfwkt cleaned up its generated artifacts. Pinned rustfmt also parsed the production edits and new workspace regression in 20261210T221541310Z-65954-jsv3as. The actual workspace regression remains unexecuted.

The governed signed Hub run 20261210T215951085Z-38921-0q5kuq was confirmed live in session 70907, reading graph owners and taking units at the last poll. The isolated fixture has not executed. The managed collector remains active. The cache audit found no verified safe reclaim candidate large enough to reach the host floor. The compiled WGPU renderer still needs the build observation produced by the held-cut activation path.

- [Workspace waiter regression](hub-guest-residency-waiter-test-2026-12-10.md)
- [Managed disk reclaim audit](managed-disk-reclaim-review-2026-12-10.md)
- [Package original receipt gate](layout-package-original-gate-2026-12-10.md)
- [Held-cut renderer verifier tests](wgpu-held-cut-verifier-audit-2026-12-10.md)
