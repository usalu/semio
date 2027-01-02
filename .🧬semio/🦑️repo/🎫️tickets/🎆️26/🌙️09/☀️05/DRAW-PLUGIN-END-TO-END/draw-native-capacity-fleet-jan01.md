# Draw native capacity and fleet readback

At this readback the exact release producer `20270101T175823340Z-67310-jfjha4` remained running with an unverified verdict. Its output shows a nested 512 MB command waiting on the governed capacity ledger behind earlier Cargo reservations; it has not produced a terminal native result. The host sample reported approximately 4.56 GB available, a 2.46 GB floor, negative 536 MB admission headroom, 11 running grants and nine waiters. The estimated wait for the leading Cargo request is not a guarantee of release progress.

Fleet host status showed only `g1-m20` as physically free, but its setup readiness loop had not reported for 512 minutes although the machine itself was current; the fleet also marked it receive-only and awake state unreported. `repo fleet why-not-ready g1-m20` confirms readiness is unverified. Physical idle status alone is not authorization or proof of a usable remote execution target. Other observed machines are busy, offline, stale or unknown. The supported `repo fleet run --on ...` route requires a ready checkout; no concrete eligible alternate was established.

No duplicate build, process termination, capacity change or configuration change was made. Continue the existing managed producer and its pinned observers; refresh this readback if fleet readiness genuinely changes.
