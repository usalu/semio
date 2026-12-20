# Native Stage at 21:14 UTC

The fleet summary reports ready, but `.cache/f/ready/state.json` retains attempt 418 as a native source-transient failure and a standing native request, with an old native completion. The native stage is currently running again: `native.tree.json` names root PID 16322 and sampled 19 processes; a process existence check returned True. The current native log contains recent Cargo compiler artifacts, so this is not evidence that the present attempt has stalled. Its completion and result must be observed before claiming the current source passed. Do not start a duplicate or kill this process merely because it has run for a long time.

The ready heartbeat PID 32141 and agent heartbeat PID 11887 were fresh in the same observation. This is separate from the historical watchdog kill, whose underlying wait remains unproven, and from replica convergence and preserved-work verification.

At 22:51 UTC the existing native wrapper PID 16322 and its Cargo process 42151 were still live. The process tree included scheduler PID 52403 and its compiler child PID 53260, which `ps` sampled at 90.9% CPU after 5:41 elapsed compiling the repo entrypoint. This is live progress evidence, not completion or a diagnosis of the older exit 143; do not start a duplicate or kill this run.
