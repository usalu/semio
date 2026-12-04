# Draw Fleet Readiness Audit

At 06:20 UTC on 2026-12-04, `repo fleet status` reported zero ready workers, 16 working workers and two without records. Eight readers, including fleet and workers, timed out, so the aggregate is not authoritative signed capacity.

The detailed worker reports showed Linux `g1-m04` waiting at tools (4/5), attempt 1, under a memory warden hold; the warden reported danger and hold, with 6,755 MB available and 8,457 MB swap used. Windows `g1-m05` was running dependencies (3/5), attempt 198; recent history included one stalled and timed-out run, and its tree report was stale and lagging. Neither gives a readiness ETA. The memory hold can clear when conditions improve, but current evidence does not establish that it will clear soon or that remaining stages will succeed.

The established exact Wasmtime guest acceptance is native `repo run @semio-tech/draw-plugin:guest-instance-check --lang=en`, with the current verified component and descriptor. An exact trusted same-engine/package cache permits the fixture's cache-only route; no such current hit was established here. Fleet `test-file` cannot inject the required model and descriptor or adopt a compiled component. It does support a separate full editor companion on a compatible Ready replica, with normal scheduler, capacity, replica and cut validation, as detailed in `fleet-companion-route-current.md`. A funded idle scheduler row by itself is not a Ready match or a reservation. The existing fresh component publisher and its source checks remain separate.

No operation was submitted, no build or collection was started, and no source was changed. The earlier route conclusions above derive from the cited ticket reports, not a fresh catalogue source audit in this bounded check.
