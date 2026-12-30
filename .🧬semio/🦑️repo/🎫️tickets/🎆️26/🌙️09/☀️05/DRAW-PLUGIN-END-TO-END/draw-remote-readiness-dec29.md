# Draw remote readiness

At the 2026-12-29 18:20 UTC status sample, no live usable alternative was established. Fleet host status listed only g1-m01 and g1-m12 free; why-not-ready identifies m01 as operator-disabled by SEMIO_READY=off, and m12 as unverified with an old readiness record. No settings were changed.

The configured remote-execution endpoint answered capabilities. Its scheduler listed 16 workers, all with headroom false, with 17 queued actions; none had both headroom and not-draining. Thus endpoint reachability is not execution readiness.

The local g1-m10 capacity summary reported 2,987 MB available, -1,082 MB admission headroom, five running grants, 12 waiters, and warden danger. The local run status listed this chat session's three command requests waiting for capacity; the active compiler-capacity holder was a separate stdio-mesh browser-describe run, not the Draw request. The snapshot reports a running state and progress/phase indicators, not proof of Draw compilation. No jobs were submitted, stopped, restarted or reconfigured.
