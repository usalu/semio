# Independent macOS Worker Sleep Guard

Stopping the earlier `caffeinate` process halted work. The replacement shell-owned process and the release supervisor had separate assertions during the December 13 repair, but the shell-owned process still depended on its session.

The worker now has a dedicated `tech.semio.worker.keep-awake` macOS LaunchAgent. Its `RunAtLoad` and `KeepAlive` properties give launchd responsibility for starting and restarting `/usr/bin/caffeinate -is` in the worker login session. This guard has its own lifecycle, independent of the two release jobs and the replica service. macOS also reports AC idle system sleep set to zero.

Repo run `20261213T165348431Z-6477-sg4f0a` validated and loaded the property list. The service manager reported the configured executable, running state and restart policy, and macOS reported both its idle system and AC system-sleep assertions. The existing `caffeinate` process and the Play supervisor assertion were still present after registration. No sleep guard was interrupted for this verification.

Operational cleanup uses the exact managed service label or a verified owned build process. Process-wide matching by executable name can terminate power protection and is unsuitable for build or replica cleanup. Keep the dedicated sleep service installed when completing or retrying release jobs.

The launchd policy applies during the worker login session. It does not prevent OS crashes or power loss. See [the crash evidence](recovered-worker-crash-2026-12-13.md) and [the portable release supervisor](release-job-runner.md).
