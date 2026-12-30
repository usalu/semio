# Release capacity audit

Read-only capacity status reported 2,785 MB available, -1,691 MB headroom, warden danger and 20 waiting requests. The active descriptor log continued to report a capacity wait (~16,701 seconds). Fleet reported g1-m12 free with 7,905 MB available, but receive-only/unsealed, awake unreported and no execution report; it is not an established alternate executor. Other fleet hosts were busy, stale, offline or unknown.

The recent successful `release-store-replay-dec30-0734.log` establishes readiness of its replay inputs, not a source-matched full glTF release artifact. No completed source-matched release candidate was established from the inspected current logs. No retries, staging, cargo jobs or host mutations were performed.
