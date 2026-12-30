# Fresh Play Graph Worker Retry

The fresh Play release remained under live native run `20261213T172324842Z-30136-vmtxia` and one supervisor attempt. Its first substantial graph slice worker, PID 39533, completed inference for all 564 project owners and started resolving module dependencies. Its last worker-log activity was around 10:39 Pacific. The worker subsequently disappeared, and the graph service requested a new plan worker without ending the launchd release or changing its source capture. The kernel and capacity logs examined did not establish the reason for the worker exit.

The current worker PID 20659 began reading existing graph inventory at about 10:42 Pacific. The macOS boot remained the same, and the supervisor assertion, original `caffeinate` assertion and restart-managed worker sleep assertion remained active. This is a graph worker interruption within one live release.

The first worker's logs showed repeated heap censuses during memory settlement. The current source repair shares the already-declared diagnostic duty budget between those censuses and periodic sampling, keeping the actual memory collection and cancellation behavior. Focused injected-time tests passed. The active release still uses the code it already captured, and no performance gain for this in-flight job is claimed.

The replacement worker later reported 3,441 MB against its 2,871 MB grant. The capacity gate automatically granted 4,805 MB to the next worker, PID 30283. Its inner log continued through selected compile imports and closure graph work. The native release itself retained its PID, source digest and supervisor attempt.

The later worktree changes for Graph and Rust collection checks, cleanup guards, replica boot fallback and the graph census budget were preserved as ten verified entries in `worker-dec13-late.zip`, SHA-256 `355d2cc3bfc3e2b9e5e88ea1b6d5b5cd12b483d90892d61dcff5b594e4085cd7`, in repo run `20261213T185602626Z-34313-el73de`.
