# Scheduler Observation at 19:52 UTC

On 2026-12-20, the fleet section of `repo fleet status --json --origin=g1-m18 --section=fleet` showed a fresh g1-m18 machine record and scheduler participation. At that instant it classified the worker as `refusing` with a short `cooling-down` reason after a memory refusal; its reported test-file width was zero because of memory. This is a point-in-time admission decision, not a permanent retirement or proof of setup completion. The record's historical offload counters also do not prove the latest native stage passed.

The separate `scheduler` section described this machine's local job scheduler and agent, not the fleet worker registration, so it must not be used by itself as evidence of fleet admission. Continue to verify both the setup result and actual fleet scheduler state after replica catch-up.
