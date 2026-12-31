# Shooting release producer observation

The run `.cache/f/runs/20261230T161826527Z-20353-ww16bl` records `state: running` for `repo --language=en run workspace:components --output=stream -- describe 🎥️shooting --profile release --facet browser --snapshot-sources`. Its output progressed through host-capacity admission and graph inventory, reporting 58,164, then 72,573, 78,831 and 78,861 distinct source observations. The producer had not reached a terminal state at this observation. The snapshot lease remained held by its repo process; the graph worker held graph leases and was progressing. Host capacity was constrained, with other requests queued.

The installed receipt previously identified by the coordinator begins `a463829`. This observation establishes no newer verified artifact or terminal failure, so it does not justify an execution recovery route. The existing producer and watcher were left intact.

## Later graph and typecheck observation

The release producer remains running in graph planning. Its inventory advanced to 22 completed owner checks, 489,485 verified memo rows and 25 durable checkpoints; those counters then stayed unchanged for approximately 139 seconds while status continued to report. This is progress since the prior observation, but the latest repeated status alone does not establish continued progress or failure.

Typecheck run `20261230T162705932Z-46408-m6bqv1` remains running at admission rather than reporting compiler results. Its log reported 375 seconds waiting for a 768 MB command grant, with 69 MB short, six requests ahead, a 5,249 MB graph-plan reservation and intermittent critical memory pressure. The adjacent typecheck run `20261230T162706930Z-46539-mz9y2i` was cancelled while waiting and provides no validation. The older identical release producer `20261230T052451939Z-94749-cqepgc` was abandoned after its owner disappeared; it provides no verified newer result. The inspected run records do not establish an alternate verified exact-source route.

## Subsequent observation

The live producer advanced to 30 completed owner checks and 43 durable checkpoints and was discovering a source closure. Repo lease status classified the graph worker as progressing. The typecheck remained queued at 658 seconds without compiler results. The installed Pages `.semio-site.json` hashes to `a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673`. Its distinct Shooting component receipt records source digest `d719180b8a08598bb6346ed7081b8e866b027452383b77c797d2a2fd217fd5ea`; the transpile receipt binds component receipt `5aca2712323319c8287d9853520fc459152733e819d84e98b37b94b218f1d052` and optimized packed core `826cf9f5ca744bf6164ac88f5f6826efad189d5682fe3d2ae27fd697e6dea23b`.

The active repo run inventory contains no independently identifiable release watcher or publisher invocation. This does not exclude a process outside that inventory. The release script pins the prior Pages receipt and verifies staged native and site inputs before acceptance and installation; a stale watcher must be reconciled with its actual captured inputs before replacement. No job was restarted and no publication was attempted during this observation.

The coordinator identified watcher PID 63583, whose startup predates the contact source pin, so its imported source list is stale. No second publisher appeared in the inspected repo run records; processes outside that inventory were not ruled out. The latest producer tail advanced again to 31 completed owner checks and 45 durable checkpoints. Existing native and fleet route audits do not establish an equivalent authorized remote build and local product-adoption path; raw remote Cargo output alone does not carry the required native author capture.

## Graph and cache follow-up

The producer remains in `graph.host.plan`, with no terminal result. Its recent reported owners changed from print to repo-lib, repo-script-providers, repo-test and stdio-plugin; in the current sequence owner checks rose from 39 to 44 and durable checkpoints from 16 to 28, with 1,299,437 verified memo rows and 66 memoized. Counters reset between slices, so the prior 45 checkpoint figure is not a comparable global total. These owner and checkpoint transitions demonstrate useful work, although they do not establish when the full plan will finish.

The repo admission snapshot reported graph-plan reserving 4,919 MB, observing 2,959 MB, and headroom of −96 MB; several Cargo requests requiring 3,584–3,945 MB were queued for memory. The Semio action cache reported 12 entries; their recorded task names do not identify a Shooting component action, so this inspection establishes no exact current-source native cache hit. Fleet host g1-m12 was reported free but receive-only/unsealed and awake status unreported; that is not evidence of an authorized release product adoption route. No build or cache mutation was launched.
