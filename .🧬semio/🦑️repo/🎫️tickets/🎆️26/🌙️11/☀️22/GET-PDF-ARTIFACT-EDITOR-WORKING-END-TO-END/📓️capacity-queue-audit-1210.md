# Capacity queue audit

The connected retry's 2,925 MB outer reservation was admitted after 316 seconds after the owner gracefully stopped an idle graph service with no queued or in-flight work. The queue audit did not change processes or launch work.

`repo capacity run --memory=<MB>` provides an explicit exact retained reservation with lineage floor checks. No supported control was found to reduce the existing planner exec's queued request in place, and the explicit option does not waive downstream unit admission. Disk-watermark collection has cooldown and backoff policies; no safe live control was identified to stop its recurring passes without changing the warden's policy.
