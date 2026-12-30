# Preflight size memory recovery

Run 20261227T082000225Z-69458-593gki was killed at size 400/835; root:dev playground:preflight held the default 768 MB while the observed process reached 1644 MB RSS under active swap. admission.ts used withRootCommandCapacityV1 without its megabytes override. Size checks already run crates serially, but Rust closure recursion retains selected source and tokens across descendant awaits; transient allocator retention is a plausible contributor, not a measured attribution.

The preflight memory schema now declares a 2048 MB root reservation: this exceeds the observed termination RSS but does not establish a safe upper bound. Size measurements call the established policy-controlled memory release between crates and receive the abort signal. Each completed or failed check and every admitted gate exit asks for settled cleanup; warden and all checks remain active.

The lifecycle test failed first because the size scan export was absent (20261227T083312657Z-36448-2ld7bt). Focused lifecycle and admission tests passed 4/4 (20261227T083505379Z-42031-5024h6). Existing full preflight fixture tests initially found a stale catalog failed-warning expectation (20261227T083536655Z-43841-o0nyrf); existing gate policy emits refuse, so the test was updated without changing the policy. The combined three suites passed 16/16, 50 assertions (20261227T083640011Z-47374-g8o9sd).

A proposed 8-crate sampled replay was canceled while waiting for normal 256 MB capacity to avoid competing with active descriptor work (20261227T083701165Z-48308-iz8rwh). No post-change RSS or full route peak has been measured. The real release retry must validate both warden behavior and actual peak; no 2048 MB full check was started here.
