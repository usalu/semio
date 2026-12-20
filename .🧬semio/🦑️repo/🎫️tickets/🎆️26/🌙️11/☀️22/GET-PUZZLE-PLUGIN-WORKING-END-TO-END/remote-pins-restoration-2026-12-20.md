# Remote pin restoration

Activation preflight failed on the missing `remotePinsWantedV1` export. The fleet ticket `worker-graph-admission-target.md` and `closure-digest-pin.md` describe the lost protocol: policy operations and bounds, pin and closure request schema, client pin collection, and worker checks. The pin collector and client remained present but the policy, request schema and worker checks had disappeared.

Restored pin and closure policy and request types, worker base digest checks, and bounded closure comparison. Worker pin paths are checked as checkout-relative and duplicate paths refused. The existing closure tests use an injected cargo-build operation because the live catalogue currently advertises cargo check rather than build; the test does not change that catalogue.

Native Bun 1.4.2 ran the pin and closure suites together: 13 passed, 135 assertions, including independent Python oracles, schema rejection, stale inputs, and waiting for convergence. This does not establish a successful live remote execution or end-to-end puzzle activation.
