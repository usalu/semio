# 🩹 First Errors of `semio-framework-capacity-decision` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m11 at 2026-12-22T00:43:42Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-pack-json-source -p semio-framework-kernel-json -p semio-framework-segmented-download-contract -p semio-framework-capacity-growth-client -p semio-framework-capacity-ledger -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-child -p semio-framework-capacity-decision-protocol -p semio-framework-capacity-decision -p semio-framework-capacity-run-request -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-capacity-lanes -p semio-framework-host-capacity-growth-tests -p semio-framework-host-capacity-tests -p semio-framework-capacity-schema -p semio-framework-process-machine-state -p semio-framework-process-metrics -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-process-js-runtime -p semio-framework-image-detach`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs:609)

```text
error[E0425]: cannot find function `physical_grant` in module `super`
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs:609:62
    |
609 |             roots.push(if row.yes("quiet"){Cow::Owned(super::physical_grant(row.clone()))}else{Cow::Borrowed(row)});
    |                                                              ^^^^^^^^^^^^^^ not found in `super`
```

## Error 2 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs:314)

```text
error[E0063]: missing field `charges` in initializer of `EvaluationContext<'_>`
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs:314:42
    |
314 |     decide_in(policy,host,ledger,waiters,EvaluationContext{now,cancelled},plan_loans)
    |                                          ^^^^^^^^^^^^^^^^^ missing `charges`
```

## Error 3 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs:318)

```text
error[E0027]: pattern does not mention field `charges`
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs:318:9
    |
318 |     let EvaluationContext{now,cancelled}=context;
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing field `charges`
    |
help: include the missing field in the pattern
    |
318 |     let EvaluationContext{now,cancelled, charges }=context;
    |                                        +++++++++
help: if you don't care about this missing field, you can explicitly ignore it
    |
318 |     let EvaluationContext{now,cancelled, charges: _ }=context;
    |                                        ++++++++++++
help: or always ignore missing fields here
    |
318 |     let EvaluationContext{now,cancelled, .. }=context;
    |                                        ++++
```

## Error 4 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs:609)

```text
error[E0425]: cannot find function `physical_grant` in module `super`
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs:609:62
    |
609 |             roots.push(if row.yes("quiet"){Cow::Owned(super::physical_grant(row.clone()))}else{Cow::Borrowed(row)});
    |                                                              ^^^^^^^^^^^^^^ not found in `super`
```

## Error 5 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs:314)

```text
error[E0063]: missing field `charges` in initializer of `EvaluationContext<'_>`
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs:314:42
    |
314 |     decide_in(policy,host,ledger,waiters,EvaluationContext{now,cancelled},plan_loans)
    |                                          ^^^^^^^^^^^^^^^^^ missing `charges`
```

## Error 6 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs:318)

```text
error[E0027]: pattern does not mention field `charges`
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs:318:9
    |
318 |     let EvaluationContext{now,cancelled}=context;
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing field `charges`
    |
help: include the missing field in the pattern
    |
318 |     let EvaluationContext{now,cancelled, charges }=context;
    |                                        +++++++++
help: if you don't care about this missing field, you can explicitly ignore it
    |
318 |     let EvaluationContext{now,cancelled, charges: _ }=context;
    |                                        ++++++++++++
help: or always ignore missing fields here
    |
318 |     let EvaluationContext{now,cancelled, .. }=context;
    |                                        ++++
```
