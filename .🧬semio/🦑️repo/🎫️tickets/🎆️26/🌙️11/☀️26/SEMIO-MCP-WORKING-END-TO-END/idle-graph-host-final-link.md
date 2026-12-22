# Graph Host During Native Final Link

At the 01:48 UTC status query, graph host PID 80338 reported `workspaces=[]`, `sliceWorkers=[]`, `queue=0`, `inFlight=0`, and `clients=1` while servicing that query. Its status RSS was about 300 MiB; the capacity record separately showed a 1,536 MiB reservation and about 772 MiB measured footprint. The old `memory.workers` entry was marked `running=false`, and is not an active slice worker. The independent `repo-mcp:install` PID 61772 was queued for its 2,048 MiB grant, rather than holding an admitted grant.

The current dev MCP staging callback invokes the direct managed `buildMcpArtifactV1` owner. The observed host status has no active graph plan or workspace, but this snapshot cannot prove that a later phase or another command will never request the service. The authored `repo service host stop` refuses when registered run clients are present unless forced; after an idle stop, a later graph request may need to start and warm the service again. No stop, restart, or resource change was performed.

## Held Note narrow-run recheck

At 06:12 UTC the current graph host PID 79014 reported `workspaces=[]`, `sliceWorkers=[]`, `queue=0`, `inFlight=0`, and two connections including the status query. Its own `liveServicesV1` descriptor reported one registered client, `nx-run@44237`, the active narrow component execution. The command’s `stopVerdictV1` refuses a normal unforced stop while any registered client exists. Therefore zero work in flight is not proof of an idle, drainable host during this run. No stop was attempted.

The host process had approximately 802 MiB RSS; its worker-thread heap is within that process and is not an additional process footprint. A subsequent capacity sample reported 7152 MB available, floor 3276 MB, headroom 1235 MB and reachable 5954 MB, with the graph service already marked serving at a 1536 MB reservation and 944 MB observed, and `workspace:components` at a 1689 MB reservation. Against a 6144 MB final, the reported reachable figure was 190 MB short at that moment. A later legitimately idle service exit might release roughly the observed resident footprint, not its whole nominal reservation as guaranteed additional room; actual re-admission depends on current samples, existing credits, other waiters and process changes.

## After the redundant replay ended

At 06:26 UTC, `liveServicesV1` reported graph host PID 79014 with `busy=0`, no registered clients and `stopping=false`. The status request saw its own one connection, no queue, no in-flight work, no slice workers and one retained idle workspace. The authored unforced stop verdict permits an empty registered-client list at that snapshot; recheck at actual stop because a new client can appear, and a later request can start the host again. No stop was performed.

No `repo-mcp:install` process or grant was visible then. Independent fleet action PID 67697 and pool PID 67743 had active project-node children; they are live work and were not touched. Host RSS was about 791 MiB. A nearby host sample had 4810 MB available, floor 3276 MB, effective headroom -2145 MB and reachable 430 MB; freeing one host footprint cannot establish enough room for the expected 4096–4887 MB re-link. These are transient observations, not a future admission promise.

## History build retry graph host

At 08:08:33 UTC, authenticated live descriptor PID 11062 showed `busy=0`, `clients=[]`, `stopping=false`; its subsequent status showed no workspaces, slice workers, plans, queue or in-flight calls. Its one socket client was the status request. Existing unforced stop eligibility permits an empty registered-client list at that snapshot; recheck immediately before a stop because another client can arrive. Host owner is launchd and future graph demand can restart it. No stop was attempted.

The host RSS was 234 MiB; the capacity record separately showed 1,536 MB reserved and 275 MB observed. A nearby sample had 7,052 MB available, floor 3,276 MB, effective headroom 1,031 MB and reachable 2,826 MB, no waiting requests. Active native staging PID 57089 held 1,077 MB. A host exit might free its actual footprint and change accounting but cannot promise the full reservation or suffice for a 4,096+ MB link. No `repo-mcp:install` grant appeared in this sample. These values can change.

## Fresh Note descriptor compilation

At 11:11 UTC authenticated graph descriptor PID 3371 had `busy=0`, `stopping=false` and registered client `nx-run@18486`. Service status showed queue and in-flight zero, no slice workers, three connections including the status query and about 713 MiB RSS. The registered client is live and descends from the current Note run: 18486 → 2940 → 2939 → 2914 → 2911. The ordinary unforced stop guard requires no registered clients, so the zero in-flight reading does not establish a stop opportunity. No process or service was stopped.

## Finite Note model graph recheck

At 12:29:53 UTC the authenticated descriptor for graph PID 4767 had `busy=0`, `clients=[]` and `stopping=false`. Its status showed no queue, in-flight work, workspace, slice worker or plan, and one connection attributable to the status query. Its owner was launchd PID 4736 and RSS about 399 MiB. The authored unforced stop verdict permits an empty registered-client list at that snapshot; recheck immediately before a stop, since later demand may connect or restart it. No stop was performed.

A nearby capacity sample had 3,906 MB available, floor 3,276 MB, effective headroom −1,516 MB and reachable 6,342 MB. Graph reserved 1,536 MB with 453 MB observed; Note model stage reserved 1,536 MB with 2,672 MB observed, with no queued gate request at that instant. An exit is not guaranteed to release its full nominal reservation as physical headroom. No grant or process was changed.
