# Late release capacity audit

The later `repo capacity status` sample showed 3,723 MB available, a 3,276 MB floor, and −1,889 MB admission spare. Release requests PID 47428 and PID 47429 each needed 768 MB and were each reported 2,657 MB short after waiting about 6,099 seconds. Estimates of service completion are not guarantees.

The release session `a4mxfpaph2` had zero running grants and two waiting requests. `repo leases status` showed no held lease owned by that session, no lease waiters, and no deadlock cycles. `repo scheduler status` showed no queued jobs, so its queue controls do not address this capacity gate. The major reported holders belong to other sessions or services; this sample does not establish that any is stale or reclaimable by the release session.

The earlier `release-capacity-queue-audit.md` correctly distinguishes memory fit from queue order. The supported next step remains leaving both requests intact while monitoring capacity and allowing active work to complete. No policy change or cancellation of another worker is justified by this evidence.
