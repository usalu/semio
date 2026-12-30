# DWG capacity ceiling refresh

Fresh repo capacity status at sample 1798457177074 reported 3,668 MB available, 3,276 MB floor, warn pressure and 2,500 MB swap used. The native evaluation reports binding budget, 1,936 MB reachable, 5,459 MB unmanaged and -2,049 MB headroom, against the 2,304 MB DWG request. This independently remains below the request but is a dynamic point-in-time ceiling, not a forecast. A near-simultaneous summary reported 12 active grants, two waiting requests, warden danger/enforce and 3,677 MB available.

The full accounting returned empty idle-grants and deadlocks arrays. PID 1665 has an active interactive-service grant and a pending upgrade, not evidence that it is an orphan. Neither accounting nor the earlier service lifecycle audit establishes a safe idle or orphan cleanup. No signals, service stops, builds, or policy changes were made.
