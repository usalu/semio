# 🩹 First Errors of `semio-framework-capacity-ledger` (tests)

Workspace `Cargo.toml`, revision `tree-20261220T1200`, checked on g1-m17 at 2026-12-20T13:14:28Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-pack-json-source -p semio-framework-kernel-json -p semio-framework-segmented-download-contract -p semio-framework-capacity-growth-client -p semio-framework-capacity-ledger -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-child -p semio-framework-capacity-decision-protocol -p semio-framework-capacity-decision -p semio-framework-capacity-run-request -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-capacity-lanes -p semio-framework-host-capacity-growth-tests -p semio-framework-host-capacity-tests -p semio-framework-capacity-schema -p semio-framework-process-machine-state -p semio-framework-process-metrics -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-process-js-runtime -p semio-framework-image-detach`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs:272)

```text
error[E0432]: unresolved import `receipt::FootprintSample`
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs:272:19
    |
272 | pub use receipt::{FootprintSample,may_serve,IdleRelease,RebuildPort,AttachmentMeter,borrowable_parent,fixed_rebuild_scope,observe_a...
    |                   ^^^^^^^^^^^^^^^ no `FootprintSample` in `receipt`
```

## Error 2 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🦀️.rs:65)

```text
error[E0560]: struct `receipt::HolderSample` has no field named `footprint`
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🦀️.rs:65:31
   |
65 |         now_ms: owner.now_ms, footprint: FootprintSample::Unmeasured }, observation.direct))
   |                               ^^^^^^^^^ `receipt::HolderSample` does not have this field
   |
   = note: available fields are: `observed_megabytes`
```

## Error 3 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🦀️.rs:65)

```text
error[E0433]: cannot find type `FootprintSample` in this scope
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🦀️.rs:65:42
   |
65 |         now_ms: owner.now_ms, footprint: FootprintSample::Unmeasured }, observation.direct))
   |                                          ^^^^^^^^^^^^^^^ use of undeclared type `FootprintSample`
```
