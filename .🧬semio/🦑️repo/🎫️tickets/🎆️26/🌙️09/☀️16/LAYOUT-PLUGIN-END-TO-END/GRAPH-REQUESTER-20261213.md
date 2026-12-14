# Graph Requester Lifetime

The gate rejects a request when `SEMIO_HOST_CAPACITY_REQUESTER` names an exited process. The live host used the detached direct route after launchd did not start. The direct host's client-bound environment list omitted the requester and handover variables, so a service can retain its starter's capacity identity beyond that client's lifetime; a later graph request then fails at the gate. The observed refusal is consistent with this mechanism; the live service's inherited value has not been independently observed.

The direct service launch now removes both requester and handover alongside grant and plan. The existing language-neutral request-owner fixture supplies both values and requires them absent in the actual detached child. The graph plan's own cancellation and gate remain unchanged. The launchd environment filter also now excludes per-client capacity and re-exec variables directly; the normal service launch had already filtered some of them. An already-running host retains its inherited environment and must be replaced through its supported owner after the source change is available.

The first focused managed request-owner test exposed a missing exit-log fixture directory and the launchd helper accepting per-client values; both were corrected before rerunning.

Managed `repo test-file` run `20261213T000418047Z-47046-yddwn0` passed: request-owner 12/12 and launchd 16/16, source snapshot `9e92ac4f3dbf`. The latter verifies the plist with Python plistlib as an independent reader.

At 00:08 UTC, a new direct host PID 50173 reported implementation `caebfbe5d77d386c1f84aec81673411d1b74db9eb048e66d750be7e0728e3c62`, promoted after the fix. Native request passed host connection and the capacity gate, receiving 1746 MB, and began graph-slice work. This is progress past the previous gate failure; the request had not yet completed when observed. Generic host status selected a different implementation and reported no host, while the direct host receipt and log show the active instance. The inherited requester value was not independently inspected.
