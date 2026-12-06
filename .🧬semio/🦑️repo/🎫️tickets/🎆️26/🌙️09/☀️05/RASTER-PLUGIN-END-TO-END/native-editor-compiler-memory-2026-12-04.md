# Native Editor Compiler Memory Suspension, 21:27 UTC

The 20:39 UTC native command started compiling after capacity admitted its 4,096 MB reservation. Cargo completed the shared host and Raster editor library, including the mask registration proof. The editor test crate reached code generation, then Cargo exited 101 after `rustc` received SIGTERM. No test verdict was produced by that run.

The host warden cancellation record `78393.3e44e7e7.json` names the editor test compiler, reports 7,927 MB against a 4,096 MB grant, and records the `danger` condition at 21:27:55.026 UTC. A separate resident runner crossed its grant in the same sampling tick. Its workload was outside this task.

I restarted the narrower command and owned-host test targets under a 3,072 MB grant, retaining the completed dependency artifacts. The editor test retry is being prepared with test-package-specific serial backend settings to lower peak memory while keeping the dependency artifacts reusable.

A small offline Cargo probe confirmed that the pinned nightly passes the bare `-Z no-parallel-backend` to the selected test package and still runs its test normally. The 21:32 UTC editor-only retry applies that package-specific profile flag, preserving the existing build directory, target, toolchain, and temporary lock file. The native command and host test configuration is unchanged.

At 22:03 UTC the 76 GiB scratch volume had 1.37 GiB free while the narrower command-and-host run was recompiling shared dependencies for a different feature selection. I stopped both owned native attempts, ejected only the ticket image, expanded it to 84 GiB, and reattached it at `/private/tmp/rx18`. The restart restores the original three-package feature selection to reuse the completed editor and host dependencies and adds the verified serial backend flag only to the editor test package. The browser build continued throughout.

The first diagnostic restart refreshed only the ticket-owned lock file because concurrent workspace dependency metadata invalidated the previous isolated resolution. At 23:20 UTC the mounted scratch volume had 1.94 GiB free before final compilation. I stopped its sole native writer, expanded the ticket image from 84 GiB to 92 GiB, and resumed the same work at 23:21 UTC with the completed artifacts in place. The managed browser compiler remained active throughout.

At 23:38 UTC Cargo stopped before compiling because the live `semio-framework-pack-json` manifest temporarily contained the `semio-framework-pack-json-core` dependency twice. A fresh read at 23:39 UTC showed that the concurrent edit had already resolved the duplicate. I made no change to that manifest and restarted the same offline native test command.

At 23:58 UTC I stopped the native diagnostic compiler while the Wasm component was waiting for its final link grant. Host free space had fallen to about 5.5 GiB with both builds active. Reclaiming only the native ticket's completed intermediates raised the observed available space to 7.09 GiB. The native scratch remained mounted with its artifacts preserved, and it can resume after the Wasm link.


## December 5 native retries

The 00:21 UTC native request cleared the shared capacity queue at 00:28. It had compiled DEFLATE by the time the steady-copy repair landed. The later PNG codec compile consequently found the new caller against the old DEFLATE metadata and stopped with a missing-method error. This run reached no Rust tests. All four changed Rust sources passed a pinned rustfmt parse after the complete edit.

The observed free space dipped below 4 GiB before the editor link. Once Cargo exited, a ticket-owned scratch inventory reclaimed 804 superseded Rust archive outputs with matching newer package and profile builds. The recorded archive allocation was 15.08 GiB, and initially observable free scratch space was 12.80 GiB. The cleanup also invalidated those exact Cargo fingerprints so a future request can rebuild any variant it selects. The diagnostic command restarted at 00:39 with the complete PNG and DEFLATE changes and the existing serial codegen profile.
