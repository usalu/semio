# 🩹 First Errors of `semio-framework-capacity-ledger` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T1200`, checked on g1-m20 at 2026-12-22T12:31:17Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-pack-json-source -p semio-framework-kernel-json -p semio-framework-segmented-download-contract -p semio-framework-capacity-growth-client -p semio-framework-capacity-ledger -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-child -p semio-framework-capacity-decision-protocol -p semio-framework-capacity-decision -p semio-framework-capacity-run-request -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-capacity-lanes -p semio-framework-host-capacity-growth-tests -p semio-framework-host-capacity-tests -p semio-framework-capacity-schema -p semio-framework-process-machine-state -p semio-framework-process-metrics -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-process-js-runtime -p semio-framework-image-detach`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests/🦀️.rs:711)

```text
error[E0599]: no method named `revise_waiter` found for struct `LedgerTransaction` in the current scope
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests/🦀️.rs:711:16
    |
711 |     assert!(tx.revise_waiter(&old, &next).unwrap());
    |                ^^^^^^^^^^^^^ method not found in `LedgerTransaction`
    |
   ::: 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs:122:1
    |
122 | pub struct LedgerTransaction { root: PathBuf, lock: writer::Writer }
    | ---------------------------- method `revise_waiter` not found for this struct
```

## Error 2 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests/🦀️.rs:712)

```text
error[E0599]: no method named `revise_waiter` found for struct `LedgerTransaction` in the current scope
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests/🦀️.rs:712:17
    |
712 |     assert!(!tx.revise_waiter(&old, &next).unwrap());
    |                 ^^^^^^^^^^^^^ method not found in `LedgerTransaction`
    |
   ::: 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs:122:1
    |
122 | pub struct LedgerTransaction { root: PathBuf, lock: writer::Writer }
    | ---------------------------- method `revise_waiter` not found for this struct
```

## Error 3 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests/🦀️.rs:716)

```text
error[E0599]: no method named `revise_waiter` found for struct `LedgerTransaction` in the current scope
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests/🦀️.rs:716:16
    |
716 |     assert!(tx.revise_waiter(&next, &serde_json::to_vec(&forged).unwrap()).is_err());
    |                ^^^^^^^^^^^^^ method not found in `LedgerTransaction`
    |
   ::: 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs:122:1
    |
122 | pub struct LedgerTransaction { root: PathBuf, lock: writer::Writer }
    | ---------------------------- method `revise_waiter` not found for this struct
```

## Error 4 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests/🦀️.rs:717)

```text
error[E0599]: no method named `revise_waiter` found for struct `LedgerTransaction` in the current scope
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧪️tests/🦀️.rs:717:16
    |
717 |     assert!(tx.revise_waiter(&next, &old).unwrap());
    |                ^^^^^^^^^^^^^ method not found in `LedgerTransaction`
    |
   ::: 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs:122:1
    |
122 | pub struct LedgerTransaction { root: PathBuf, lock: writer::Writer }
    | ---------------------------- method `revise_waiter` not found for this struct
```
