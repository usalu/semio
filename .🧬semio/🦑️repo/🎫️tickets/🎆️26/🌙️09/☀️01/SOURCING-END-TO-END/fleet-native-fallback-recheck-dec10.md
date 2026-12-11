# Fleet Availability Recheck

The full fleet status at 2026-12-10T18:25:34.289000+00:00 reported 0 ready workers and 0 fleet offloads in the returned window. Worker, fleet, and memory detail readers were among the failed sources (backlog, broken, health, fleet, workers, memory, rates). The only returned worker row was an offline macOS record. The result does not establish that all machines are offline, but it does not identify a qualified Linux, Windows, or macOS worker for these tests. The native fallback remains in use. No daemon was restarted or worker state changed.


## Worker Recheck at 01:09 UTC on December 11

The full `workers` section reported zero idle, two ready, four working, six silent, six offline and one absent. Both ready rows were still at the `workspace` worker stage. `g1-m17` reported 6,617 MB available with 13 failures and zero successes over its observed window. `g1-m18` provided no available-memory sample and reported ten failures with zero successes. The fleet summary timed out on the fleet source and reported zero fleet offloads in its current tally. No remote worker was qualified for the remaining build owners from this evidence. The active React compilation and all queued owners continue on the normal local route.
