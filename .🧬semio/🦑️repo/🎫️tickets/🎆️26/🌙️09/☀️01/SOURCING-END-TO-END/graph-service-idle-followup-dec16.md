# Graph Service Idle Follow-up

At 13:59–14:00 UTC, read-only status identifies PID 94621 as the shared launchd-owned graph service, not a child of the now-absent former OS-MCP caller 44491. Parent 94571 is the service door under PID 94401, adopted by PID 1; PID 94771 is its reaper. The official status reports 0 workspaces, 0 running, 0 waiting and a 1,536 MB interactive-service grant. The coordinator's JSON status reports instance `7dbcf6327c1d5eaf`, `inFlight=0`, `queue=0`, empty workspaces and slice workers, with one client that may be the status request itself.

The host log's last non-heartbeat request found was answered at 09:08:11 UTC after a `Retired graph member changed` refusal; later sampled lines were service heartbeats. Capacity status listed no graph-plan grant or pending graph-plan, and the graph service grant was one holder contributing to a current Hub growth wait. `lsof -nP -U` showed the service listening socket and its additional Unix peer as its own reaper stdin; `lsof -iTCP:6090` showed a listener without established connections. These are point-in-time observations, not proof future callers cannot arrive. The first CPU sample showed a brief 115.9% and a later sample 1.4%, so the daemon is not an OS zombie.

No independent live caller or active slice was found at this snapshot. Any decision to stop the daemon must use fresh official instance and work checks and the official draining service stop, which can handle a race with new requests; this audit sent no signal and made no runtime change.


## Graceful release at 15:01 Berlin

The fresh official status immediately before the action verified the exact launchd-owned service PID 94621 and instance `7dbcf6327c1d5eaf`, no workspace or slice registrations, zero in-flight and queued work, and only the status client. Its former requesting process had exited. The supported `repo service host stop` operation drains outstanding requests and its service restarts on demand.

Managed run `20261216T140101783Z-23655-cusoa9` reported a clean stop of PID 94621 alone. The following capacity observation `20261216T140118187Z-23856-f8tqen` verified that the process and 1,536 MB grant had gone. Same Hub owner 26568 held 768, 3,862, and 892 MB grants with no waiters and normal host pressure. The Hub owner and backup snapshot were left in place.
