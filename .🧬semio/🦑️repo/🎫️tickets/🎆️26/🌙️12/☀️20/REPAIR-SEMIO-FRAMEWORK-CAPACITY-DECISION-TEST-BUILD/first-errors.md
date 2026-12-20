# 🩹 First Errors of `semio-framework-capacity-decision` (tests)

Workspace `Cargo.toml`, revision `tree-20261220T1200`, checked on g1-m17 at 2026-12-20T13:14:28Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-pack-json-source -p semio-framework-kernel-json -p semio-framework-segmented-download-contract -p semio-framework-capacity-growth-client -p semio-framework-capacity-ledger -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-child -p semio-framework-capacity-decision-protocol -p semio-framework-capacity-decision -p semio-framework-capacity-run-request -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-capacity-lanes -p semio-framework-host-capacity-growth-tests -p semio-framework-host-capacity-tests -p semio-framework-capacity-schema -p semio-framework-process-machine-state -p semio-framework-process-metrics -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-process-js-runtime -p semio-framework-image-detach`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs:87)

```text
error[E0061]: this function takes 5 arguments but 6 arguments were supplied
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs:87:18
    |
 87 |     let mut full=super::lend::evaluate(policy,host,ledger,waiters,now,cancelled)?;
    |                  ^^^^^^^^^^^^^^^^^^^^^                            --- --------- unexpected argument #6 of type `&dyn Fn() -> bool`
    |                                                                   |
    |                                                                   expected `EvaluationContext<'_>`, found `f64`
    |
note: function defined here
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🤲️lend/🦀️.rs:169:15
    |
169 | pub(super) fn evaluate(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],context:EvaluationContext<'_>)->Option<Value>{
    |               ^^^^^^^^                                                            -----------------------------
help: remove the extra argument
    |
 87 -     let mut full=super::lend::evaluate(policy,host,ledger,waiters,now,cancelled)?;
 87 +     let mut full=super::lend::evaluate(policy,host,ledger,waiters,/* EvaluationContext<'_> */)?;
    |
```

## Error 2 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs:112)

```text
error[E0061]: this function takes 5 arguments but 6 arguments were supplied
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs:112:18
    |
112 |     let mut full=super::lend::evaluate(policy,host,ledger,waiters,now,cancelled)?;
    |                  ^^^^^^^^^^^^^^^^^^^^^                            --- --------- unexpected argument #6 of type `&dyn Fn() -> bool`
    |                                                                   |
    |                                                                   expected `EvaluationContext<'_>`, found `f64`
    |
note: function defined here
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🤲️lend/🦀️.rs:169:15
    |
169 | pub(super) fn evaluate(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],context:EvaluationContext<'_>)->Option<Value>{
    |               ^^^^^^^^                                                            -----------------------------
help: remove the extra argument
    |
112 -     let mut full=super::lend::evaluate(policy,host,ledger,waiters,now,cancelled)?;
112 +     let mut full=super::lend::evaluate(policy,host,ledger,waiters,/* EvaluationContext<'_> */)?;
    |
```

## Error 3 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs:245)

```text
error[E0061]: this function takes 8 arguments but 7 arguments were supplied
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs:245:29
    |
245 |             let observation=light_lane::lend_lane(policy,host,&charged,waiters,&heavy,observation,context)?;
    |                             ^^^^^^^^^^^^^^^^^^^^^---------------------------------------------------------
    |                                                  |                                                |
    |                                                  |                                                expected `f64`, found `EvaluationContext<'_>`
    |                                                  argument #8 of type `&dyn Fn() -> bool` is missing
    |
note: function defined here
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs:73:15
    |
 73 | ...fn lend_lane(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],lane_host:&Value,evaluation:Value,now:Number,cancelled:&dyn Fn()->bool)->...
    |       ^^^^^^^^^                                                                                              ---------- -------------------------
help: provide the argument
    |
245 -             let observation=light_lane::lend_lane(policy,host,&charged,waiters,&heavy,observation,context)?;
245 +             let observation=light_lane::lend_lane(policy, host, &charged, waiters, &heavy, observation, /* f64 */, /* &dyn Fn() -> bool */)?;
    |
```

## Error 4 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs:246)

```text
error[E0061]: this function takes 8 arguments but 7 arguments were supplied
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs:246:13
    |
246 |             light_lane::lend_lane_to_lent(policy,host,&charged,waiters,&heavy,observation,context)?
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^---------------------------------------------------------
    |                                          |                                                |
    |                                          |                                                expected `f64`, found `EvaluationContext<'_>`
    |                                          argument #8 of type `&dyn Fn() -> bool` is missing
    |
note: function defined here
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs:106:15
    |
106 | ...fn lend_lane_to_lent(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],lane_host:&Value,evaluation:Value,now:Number,cancelled:&dyn Fn()->bool)->...
    |       ^^^^^^^^^^^^^^^^^                                                                                              ---------- -------------------------
help: provide the argument
    |
246 -             light_lane::lend_lane_to_lent(policy,host,&charged,waiters,&heavy,observation,context)?
246 +             light_lane::lend_lane_to_lent(policy, host, &charged, waiters, &heavy, observation, /* f64 */, /* &dyn Fn() -> bool */)?
    |
```

## Error 5 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs:87)

```text
error[E0061]: this function takes 5 arguments but 6 arguments were supplied
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs:87:18
    |
 87 |     let mut full=super::lend::evaluate(policy,host,ledger,waiters,now,cancelled)?;
    |                  ^^^^^^^^^^^^^^^^^^^^^                            --- --------- unexpected argument #6 of type `&dyn Fn() -> bool`
    |                                                                   |
    |                                                                   expected `EvaluationContext<'_>`, found `f64`
    |
note: function defined here
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🤲️lend/🦀️.rs:169:15
    |
169 | pub(super) fn evaluate(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],context:EvaluationContext<'_>)->Option<Value>{
    |               ^^^^^^^^                                                            -----------------------------
help: remove the extra argument
    |
 87 -     let mut full=super::lend::evaluate(policy,host,ledger,waiters,now,cancelled)?;
 87 +     let mut full=super::lend::evaluate(policy,host,ledger,waiters,/* EvaluationContext<'_> */)?;
    |
```

## Error 6 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs:112)

```text
error[E0061]: this function takes 5 arguments but 6 arguments were supplied
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs:112:18
    |
112 |     let mut full=super::lend::evaluate(policy,host,ledger,waiters,now,cancelled)?;
    |                  ^^^^^^^^^^^^^^^^^^^^^                            --- --------- unexpected argument #6 of type `&dyn Fn() -> bool`
    |                                                                   |
    |                                                                   expected `EvaluationContext<'_>`, found `f64`
    |
note: function defined here
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🤲️lend/🦀️.rs:169:15
    |
169 | pub(super) fn evaluate(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],context:EvaluationContext<'_>)->Option<Value>{
    |               ^^^^^^^^                                                            -----------------------------
help: remove the extra argument
    |
112 -     let mut full=super::lend::evaluate(policy,host,ledger,waiters,now,cancelled)?;
112 +     let mut full=super::lend::evaluate(policy,host,ledger,waiters,/* EvaluationContext<'_> */)?;
    |
```

## Error 7 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs:245)

```text
error[E0061]: this function takes 8 arguments but 7 arguments were supplied
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs:245:29
    |
245 |             let observation=light_lane::lend_lane(policy,host,&charged,waiters,&heavy,observation,context)?;
    |                             ^^^^^^^^^^^^^^^^^^^^^---------------------------------------------------------
    |                                                  |                                                |
    |                                                  |                                                expected `f64`, found `EvaluationContext<'_>`
    |                                                  argument #8 of type `&dyn Fn() -> bool` is missing
    |
note: function defined here
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs:73:15
    |
 73 | ...fn lend_lane(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],lane_host:&Value,evaluation:Value,now:Number,cancelled:&dyn Fn()->bool)->...
    |       ^^^^^^^^^                                                                                              ---------- -------------------------
help: provide the argument
    |
245 -             let observation=light_lane::lend_lane(policy,host,&charged,waiters,&heavy,observation,context)?;
245 +             let observation=light_lane::lend_lane(policy, host, &charged, waiters, &heavy, observation, /* f64 */, /* &dyn Fn() -> bool */)?;
    |
```

## Error 8 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs:246)

```text
error[E0061]: this function takes 8 arguments but 7 arguments were supplied
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs:246:13
    |
246 |             light_lane::lend_lane_to_lent(policy,host,&charged,waiters,&heavy,observation,context)?
    |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^---------------------------------------------------------
    |                                          |                                                |
    |                                          |                                                expected `f64`, found `EvaluationContext<'_>`
    |                                          argument #8 of type `&dyn Fn() -> bool` is missing
    |
note: function defined here
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs:106:15
    |
106 | ...fn lend_lane_to_lent(policy:&Value,host:&Value,ledger:&[Value],waiters:&[Value],lane_host:&Value,evaluation:Value,now:Number,cancelled:&dyn Fn()->bool)->...
    |       ^^^^^^^^^^^^^^^^^                                                                                              ---------- -------------------------
help: provide the argument
    |
246 -             light_lane::lend_lane_to_lent(policy,host,&charged,waiters,&heavy,observation,context)?
246 +             light_lane::lend_lane_to_lent(policy, host, &charged, waiters, &heavy, observation, /* f64 */, /* &dyn Fn() -> bool */)?
    |
```
