# Descriptor capacity check

The read-only `repo capacity status --language=en` reported 5,037 MB available, a 2,457 MB floor and −1,176 MB spare, with 14 running and one waiting. Request `u9Sdhz_-CeJ2oP5NwBlwfQ` was lent while queued, so its 640 MB reservation and one core counted for nobody; its growing request required at least 2,304 MB, with 3,480 MB short. The status named the active GIS descriptor process, graph service, and fleet worker service as the largest blockers. Its 450-second estimate is only an estimate.

The authored resident-server policy books an idle interactive service for its lifetime based on its class prior or measured footprint with a floor. The graph host's standing claim is infrastructure, protected from suspension and only cancellable in severe danger after other cancellable subjects; its lifecycle drains superseded generations without ending connected clients or plans. Current status does not establish that any named service is idle and safe to end. The guard was calm at the time of this reading, with automated enforcement enabled.

No supported non-disruptive capacity-release action was established from this evidence. Await the normal release and admission; no process was signalled, stopped, restarted, or reconfigured, and no other worker was acted upon.

## Idle graph drain at 02:22 UTC

The later official service status `20261230T022232974Z-87925-l35w92` identified PID 42498, no running or waiting work, no registered workspaces, and exactly one completed plan. Its configured idle window was 1,800 seconds, and the sole Rewriting descriptor plan had completed at 00:44 UTC. The documented `repo service host stop` drains requests before stopping; the single reported process exited with status zero in `20261230T022242461Z-89100-kn65l7`. The next capacity sample showed the graph service grant absent. The descriptor request retained priority top and still reported a memory wait. Repository plans start the graph service on demand. No process signal or other service stop was issued.

## Replacement graph drain at 05:27 UTC

The sole replacement `20261230T043222095Z-58444-qkfm9y` verified 1,602 owners and its 17-task graph. Request `d7T6L-hCUGu8vwmebTROyQ` retained top priority for task execution with a 2,304 MB minimum, while the initial 640 MB reservation was lent. Official graph status `20261230T052731543Z-83563-gp3jr5` showed one completed plan and zero running or waiting requests or registered workspaces, resident 1,138.7 MB. The graceful stop `20261230T052735083Z-83788-4fair6` stopped that single graph service. Its 1,226 MB scheduler grant was absent in the next sample. The build request remained queued at that sample, with 799 MB of scheduler headroom.
