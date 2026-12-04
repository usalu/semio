# Native Editor Compiler Memory Suspension, 21:27 UTC

The 20:39 UTC native command started compiling after capacity admitted its 4,096 MB reservation. Cargo completed the shared host and Raster editor library, including the mask registration proof. The editor test crate reached code generation, then Cargo exited 101 after `rustc` received SIGTERM. No test verdict was produced by that run.

The host warden cancellation record `78393.3e44e7e7.json` names the editor test compiler, reports 7,927 MB against a 4,096 MB grant, and records the `danger` condition at 21:27:55.026 UTC. A separate resident runner crossed its grant in the same sampling tick. Its workload was outside this task.

I restarted the narrower command and owned-host test targets under a 3,072 MB grant, retaining the completed dependency artifacts. The editor test retry is being prepared with test-package-specific serial backend settings to lower peak memory while keeping the dependency artifacts reusable.

A small offline Cargo probe confirmed that the pinned nightly passes the bare `-Z no-parallel-backend` to the selected test package and still runs its test normally. The 21:32 UTC editor-only retry applies that package-specific profile flag, preserving the existing build directory, target, toolchain, and temporary lock file. The native command and host test configuration is unchanged.

At 22:03 UTC the 76 GiB scratch volume had 1.37 GiB free while the narrower command-and-host run was recompiling shared dependencies for a different feature selection. I stopped both owned native attempts, ejected only the ticket image, expanded it to 84 GiB, and reattached it at `/private/tmp/rx18`. The restart restores the original three-package feature selection to reuse the completed editor and host dependencies and adds the verified serial backend flag only to the editor test package. The browser build continued throughout.
