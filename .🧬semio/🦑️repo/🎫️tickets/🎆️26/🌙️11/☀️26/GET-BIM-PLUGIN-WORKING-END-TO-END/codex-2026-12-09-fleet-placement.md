# Fleet Placement Cross-Check

At 1796855421533 ms, `repo fleet status --section=workers` reported two ready macOS workers and zero idle workers. `g1-m12` is a new conditional candidate: workspace stage 5/5, ready, no refusal, 6,715 MB available memory, no memory hold, and host free 21,220,515,840 bytes (disk observation 168 seconds old). Its tree comparison reports 61 differing files and a lagging, stale verdict. This is checkout-stage readiness, not proof of an up-to-date eligible checkout, a schedulable 4,096 MB grant, or sufficient Rust image free space. The reported disk figure is host free, not image free.

`g1-m06` remains ready but has already timed out on a real offer; its host-free observation is 12,200,648,704 bytes and 515 seconds old, with a stale lagging tree comparison. Windows `g1-m05` is silent with a running native stage and approximately 10,496-second-old worker data; its apparent 29,091 MB available is not fresh enough to support placement. Other workers are working, offline, or absent in this status.

The separate `repo fleet status --section=fleet` request failed with connection refused (os error 61), so current authoritative fleet scheduling eligibility and headroom were not available. No offer was submitted. Recheck the fleet service and current checkout/placement status before relying on `g1-m12`.
