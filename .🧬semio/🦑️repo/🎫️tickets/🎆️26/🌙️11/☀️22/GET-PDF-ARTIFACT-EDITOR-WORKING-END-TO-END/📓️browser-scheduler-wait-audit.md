# Browser Scheduler Wait Audit

Scheduler status showed a 2,048 MB capacity run queued for 966 seconds under the same agent that already had two running scheduler jobs (1,024 MB for 22,942 seconds and 2,048 MB for 1,046 seconds). Scheduler policy sets `maxPerAgent` to 2, and the eligibility filter requires the owner to have fewer running jobs than that limit. The queued browser cannot start until one legitimate running slot is released. The long-lived 1,024 MB holder was not established to be stale.

Capacity status showed zero waiting because this request was still queued upstream at the scheduler, not yet in machine capacity admission. At the sample, 3.2 GiB was available, pressure was warn, swap was 6.1 GiB and accounting showed negative spare above the floor; physical capacity can also constrain the subsequent admission. Scheduler writer-lock messages alone do not establish the queue cause. No running work was changed.
