# Rust Growth Preview Investigation

The existing growth preview vectors require `wait: true` and `growthRequired: true`, and reject any simultaneous `fleetOnly` marker. They do not establish an offload action independently of the scheduler hook.

The current admission Rust source contains no offload hook, headroom probe, `OFFLOAD_PROBE` constant or `offloaded` call. Its main path directly invokes local `scheduled` and reports its admission failure. The admission policy also has no `offloadHook` property. The existing hook test expects both the missing policy and complete hook implementation, including permission checks that prevent recursive launcher creation.

Focused run `20261216T195000885Z-16963-b0o1mv` reports three failures and one skipped test for these missing pieces. Adding a parser alone would be unreachable; restoring the hook safely requires its policy, guarded launcher, bounded probe, fallback and process-level verification. No Rust or protocol schema was changed in this investigation.
