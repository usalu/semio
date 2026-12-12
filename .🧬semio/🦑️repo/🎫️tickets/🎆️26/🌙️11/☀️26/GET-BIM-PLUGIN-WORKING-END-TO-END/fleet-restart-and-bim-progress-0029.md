# Fleet Restart Check and BIM Progress

## Local fleet worker

At 00:29 UTC on December 11 (December 10 local time), the machine record and live lock identify this Mac as `g1-m15`. It is one of the coordinator’s partial-upgrade workers. The prior child, PID 46573, is gone. The supervisor respawned child PID 70045 at 00:21:59 UTC and the live lock and heartbeat confirmed activity. The child is in phase `open` on sealed fallback `f0e53c08d467…`. The installed supervisor still reports `starting`.

The supervisor tried the worktree twice and each attempt exited 70. One boot of sealed `68684e9ba6dc…` was ended after its health activity blocked the event loop for 121 seconds. The next boot of that snapshot did not become ready in 900 seconds. The supervisor then fell back to `f0e53c08d467…`. The upgrade state remains `recovering/restart` for `68684e9ba6dc… → 444503dde166…`. The intended snapshot is absent from the local sealed-code cache. The fleet status readers failed to confirm the worker remotely.

The installation log records a concrete self-check failure for the live source. The replica imports `codeSharingQuietV1`, `codeSnapshotStaleV1`, and `codeSharingFirstAtV1` from resilience, but the live tree does not define those names. The latest missing named export logged is `codeSharingQuietV1`. The respawn condition has already been exercised. Another blind restart would revisit the boot failure. No daemon was stopped by this session.

Evidence: repo runs `20261211T002813528Z-75255-xt5k6t`, `20261211T002826184Z-75428-7aigr2`, `20261211T002833374Z-75544-u6mv0j`, `20261211T002853295Z-75801-qhsak2`, `20261211T002910476Z-76121-ciq4oc`, `20261211T002919816Z-76244-etppou`, and `20261211T002924082Z-76308-yfn0r7`.

At 00:30:42 UTC the heartbeat was 0.8 seconds old, with zero completed replica turns. The local identity and daemon liveness are verified. Replica readiness and upgrade acceptance remain unverified. A bounded search found no matching implementation in the retained snapshots, and no authenticated local copy of the exact bridge.

## BIM status and finish conditions

The narrowed IFC-owner lane resolved its full locked dependency graph for Apple Silicon with `testkit` under the ordinary stage route. Managed outer run `20261211T002320728Z-70904-62vwlr` and actual Cargo `20261211T002536874Z-73068-xalrz8` exited zero. Stage reported 111.3 seconds including the overlay, and both overlay forms were confirmed removed. The graph has 803 reachable identities against 995 for the viewer. All 537 prior compilation starts match this smaller graph by name and version. This gives a narrower test owner and establishes manifest and dependency resolution. The test binary and emitted IFC identity assertions still need to run.

The exact browser guest lifecycle and authenticated publisher passed separately. The six browser export isolations, Office/edited Demo, matching emitted IFC and BCF identities, registered Stdio file-worker path, and native House interaction and reopen checks remain open. The staged IFC exporter parity assertion does not cover the separate cold BCF behavior.

The last viewer Rust attempt was stopped as the Rust image fell below its soft floor. Warden later held fresh heavy work due to macOS memory warning. At 00:28 UTC, it reported 3,765 MiB available, about 513 MiB below the effective spare threshold, 696 MiB in swap, and zero suspensions. Its largest unmanaged group was ChatGPT at approximately 2.2 GiB and 33 processes. The installer used approximately 1.6 GiB against 726 MiB reserved, and the interactive service used approximately 533 MiB against 320 MiB reserved. Those are current pressure contributors. The evidence here does not attribute the original Claude pause to any one process. Rust image headroom was 15.28 GiB and host disk headroom 26.87 GiB. Work used lightweight parallel agents for graph comparison and resource observation. New memory-heavy work stayed behind the guard. There is no reliable finish time until the test lane has both memory and disk admission, and the cold BCF gap has a verified integration path.

## Longer-term development speed

1. Preserve exact Rust unit closures across retries and machines, keyed by source, lockfile, resolved features, compiler, host, target and action. Track peak disk and memory by those same keys so scheduling can size cold builds and exploit real warm caches before starting.
2. Keep the IFC emitter identity and export-format acceptance tests at their smallest owners. Run those on each source change, with a pinned integration harness for the exact browser/native/Stdio chain. Publish structured stage receipts and preserve independently verifiable test outputs.
3. Put compiler, installer and browser process trees under one memory and disk admission model. Reserve for interactive applications, refresh observed peaks, and use hysteresis to stop and resume the most reclaimable work. Keep bounded summaries, full logs on disk, and reliable cleanup on cancellation. The bounded Cargo stage summary implementation passed its focused suite; live adoption of the final source still needs verification.
4. Require the exact signed bridge and module closure to pass a low-cost self-check before restart. Have the supervisor distinguish a heartbeat, replica readiness and upgrade acceptance in its receipts. Preserve the last known working snapshot and expose the reason for fallback so a failed upgrade does not trigger repeated blind restarts.
