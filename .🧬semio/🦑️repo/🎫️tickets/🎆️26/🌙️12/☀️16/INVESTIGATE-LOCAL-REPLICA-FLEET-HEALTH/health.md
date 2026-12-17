# Local Replica Fleet Health

Machine: g1-m15 (Uelis-Mini-6), macOS. The requested prompt file was not found in checked home locations or a bounded repository search.

At 16:39 UTC, the replica and fleet-mesh were running, synchronization on, shared store reachable, 29.4 GiB disk free, 762 incoming files queued and zero journal events behind for g1-m15. The same incoming queue count was reported 53 seconds later; convergence is unproven. Peer deletion holds for g1-m01, g1-m03, g1-m08 and g1-m10 need independent review.

Capacity status reported normal memory pressure, 7589 MB available of 16384 MB and 880 MB swap in use. Active jobs and reservations cause build-capacity waits. PID 90454 had run over 8 hours at about 90% CPU holding a checkout snapshot in a Codex session; its ownership and purpose were not established, so it was not stopped. The replica was already running and no service restart was performed.

Queue progress, the snapshot process, and the unavailable prompt remain unresolved.
