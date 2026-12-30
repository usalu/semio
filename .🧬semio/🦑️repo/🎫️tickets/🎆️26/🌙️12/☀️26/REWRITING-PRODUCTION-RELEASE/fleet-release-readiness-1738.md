# Fleet readiness during the current native release wait

The repo-owned readiness check still found no new route for the current exact target. g1-m16 is serving in degraded mode while its native setup reports 19,040 MiB free against 27,890 MiB for the dependency image. g1-m21 serves its last good implementation, state `85931eb22427`, while the newer bundle fails to resolve the Flow grant import. These are readiness observations and do not establish an eligible exact fresh-graph worker or an artifact return route. [Fresh graph exchange audit](fleet-graph-exchange-1341.md)

The native release continues as the single canonical run. Its 2,304 MB outer grant had not been issued after more than 10,500 seconds, as recorded on capacity blocker `g1-m07-829`. No additional compilation or remote mutations were started in this check. [Capacity queue audit](capacity-queue-1711.md)
