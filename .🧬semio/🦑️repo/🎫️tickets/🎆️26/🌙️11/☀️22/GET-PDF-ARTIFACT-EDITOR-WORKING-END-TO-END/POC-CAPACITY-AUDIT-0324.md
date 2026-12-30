# PoC admission audit — 2026-12-27 03:24 UTC

Read-only inspection; no work, cache cleanup, processes, leases or capacity grants were stopped or changed. Repo capacity and lease views are point-in-time snapshots.

At the first snapshot, 12 active grants were interactive services. All 12 recorded PIDs existed and were live under `ps` and signal-0 checks. Published shared-image and artifact leases were present, with some services progressing and some marked silent. Silence and duration do not prove an owner is idle, disconnected, dead or ours; this audit identifies no provably dead or owned stale grant and no safe stop of other work. No lease deadlock cycle was reported.

Managed headroom changed from 1,980 to 1,640 MB during consecutive views. The 1,400 MB browser request was marked queue-order despite nominal headroom; 7,680 MB Cargo was waiting on memory and 3,736 MB Cargo was marked queue-order, as were other requests. Some smaller requests were marked backfilled. The live queue is subject to admission ordering, so headroom alone does not guarantee a particular request starts. The host-capacity status command maps evaluated decisions and uses queue-order as fallback (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🦀️.rs:211`); do not infer a process is stale from that label.

The later summary measured 5,949 MB physical availability and a 3,276 MB floor, but managed headroom was −497 MB after reservations/commitments, with 13 grants. Its disk sample was 13,973,438,464 bytes free, at hard level. Disk reclamation may unblock a disk guard but does not itself produce a memory grant or overcome queue priority. Neither the physical free-minus-floor arithmetic nor historical grants prove Rel22 or a browser can be admitted now.

The supported non-disruptive path is to retain the existing governed waiters and allow the scheduler to re-evaluate after normal release or backfill; no deterministic release time or safe additional relief was demonstrated. The coordinator owns any approved CAS maintenance. There was no attempted browser or compiler start.
