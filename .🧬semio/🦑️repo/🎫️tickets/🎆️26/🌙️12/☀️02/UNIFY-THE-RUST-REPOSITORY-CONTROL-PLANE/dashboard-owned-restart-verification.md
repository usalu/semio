# Dashboard-owned task journal across restart

The established contract distinguishes dashboard-owned task history, which is journal-restored, from the deliberately ephemeral agent observation projection. `dashboard-agent-activity.md` explicitly states that agent observations are not recovered across daemon restarts. The prior suggestion to persist those observations was a proposed feature, not a regression against the current contract.

The ticket harness `verify-dashboard-owned-restart.py` passed against the actual retained standalone dashboard `🗑️generated/dash-lat/named-final`, SHA-256 `2019f946ff81d25b78a85321469dc1468ddb59d5f64d9b9e680fbcbfc7e15704`. In an isolated private checkout and real same-user daemon socket it sent the supported hello, attach and spawn frames for a real harmless Python child, observed its output and terminal exit-0 receipt, stopped the daemon normally, restarted it for the same checkout, requested the session list and compared the full restored receipt to the original. It then subscribed and observed the original output replay. The full record, process ID, timestamps, status, command and exit code matched. The test owns and cleans its checkout and both daemons. This is a headless IPC proof on macOS, not a keyboard or Windows proof and not a test of the latest successor binary.

Reproduce from the repository root with the ticket variable `T` set to this directory:

```sh
"$T/🗑️generated/recovery-seed/repo" tools exec --light python -- "$T/verify-dashboard-owned-restart.py" "$T/🗑️generated/dash-lat/named-final" "$T/🗑️generated"
```

The harness uses the generated directory as its working directory and a relative private runtime socket, avoiding the platform socket path limit while keeping generated state inside the ticket. Earlier setup attempts failed before the relevant check because the peer resolved that relative socket from the wrong working directory and because attach does not itself enumerate historical sessions; the final harness resolves the socket from the daemon working directory and uses the public `list` request before subscribing. No product files were changed.
