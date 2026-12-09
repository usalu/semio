# 🩹 First Errors of `semio-os-store-presence` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:21:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-engine -p semio-os-store-engine-derived -p semio-os-store-engine-stage -p semio-os-store-engine-close -p semio-os-store-engine-core -p semio-os-store-engine-bundle -p semio-os-store-envelope -p semio-os-store-config -p semio-os-store-projection -p semio-os-store-one-item -p semio-os-store-one-item-publication -p semio-os-store-initialization-runtime -p semio-os-store-engine-owners -p semio-os-store-initialization-replay -p semio-os-store-presence -p semio-os-presence-native-snapshot -p semio-os-store-mutation-report -p semio-os-store-ledger -p semio-os-store-message-ledger -p semio-os-store-space -p semio-os-store-space-history -p semio-os-store-codec-factory -p semio-os-store-codec-registry -p semio-os-store-owned-schema-decode`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../🚫️rejection/🧪️tests/🔬️unit/🦀️.rs:32)

```text
error[E0593]: closure is expected to take 1 argument, but it takes 0 arguments
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../🚫️rejection/🧪️tests/🔬️unit/🦀️.rs:32:20
   |
32 | ... = observed_step(CLOSE_GRANT, || semio_framework_value::RetainedWorkOutcome { result: original.close_step(CLOSE_GRANT), work: 1 });
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^--^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |       |                          |
   |       |                          takes 0 arguments
   |       expected closure that takes 1 argument
   |
help: consider changing the closure to take and ignore the expected argument
   |
32 |         let step = observed_step(CLOSE_GRANT, |_| semio_framework_value::RetainedWorkOutcome { result: original.close_step(CLOSE_GRANT), work: 1 });
   |                                                +
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../🚫️rejection/🧪️tests/🔬️unit/🦀️.rs:32)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../🚫️rejection/🧪️tests/🔬️unit/🦀️.rs:32:123
   |
32 | ...result: original.close_step(CLOSE_GRANT), work: 1 });
   |                     ---------- ^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                     |
   |                     arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../👥️presence-store-and-peers-publication/🦀️.rs:88:12
   |
88 |     pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, semi...
   |            ^^^^^^^^^^            ----------------------------------------------------------------
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs:117)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs:117:143
    |
117 | ...rkOutcome { result: read.step(grant), work: 1 })?;
    |                             ^^^^-------
    |                                 ||
    |                                 |expected `usize`, found `RetainedCloneGrant`
    |                                 argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
117 -         let step=semio_framework_job::close_original_retained_step(cx,demand,|grant|semio_framework_value::RetainedWorkOutcome { result: read.step(grant), work: 1 })?;
117 +         let step=semio_framework_job::close_original_retained_step(cx,demand,|grant|semio_framework_value::RetainedWorkOutcome { result: read.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */), work: 1 })?;
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs:117)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs:117:138
    |
117 | ...esult: read.step(grant), work: 1 })?;
    |           ^^^^^^^^^^^^^^^^ expected `Result<RetainedCloneStep, ValueError>`, found `RetainedWorkPoll<RetainedCloneStep, _>`
    |
    = note: expected enum `Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError>`
               found enum `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs:206)

```text
error[E0593]: closure is expected to take 1 argument, but it takes 0 arguments
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs:206:9
    |
206 | ...   observed_step(CLOSE_GRANT, || semio_framework_value::RetainedWorkOutcome { result: owner.maintenance_local_reads_step(CLOSE_GRANT), work: 1 });
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^--^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |       |                          |
    |       |                          takes 0 arguments
    |       expected closure that takes 1 argument
    |
help: consider changing the closure to take and ignore the expected argument
    |
206 |         observed_step(CLOSE_GRANT, |_| semio_framework_value::RetainedWorkOutcome { result: owner.maintenance_local_reads_step(CLOSE_GRANT), work: 1 });
    |                                     +
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs:206)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs:206:127
    |
206 | ... owner.maintenance_local_reads_step(CLOSE_GRANT), work: 1 });
    |           ---------------------------- ^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |           |
    |           arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../👥️presence-store-and-peers-publication/🦀️.rs:201:12
    |
201 |     pub fn maintenance_local_reads_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_frame...
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^            ----------------------------------------------------------------
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs:206)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs:206:92
    |
206 | ...lt: owner.maintenance_local_reads_step(CLOSE_GRANT), work: 1 });
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Result<_, _>`, found `RetainedWorkPoll<RetainedCloneStep, _>`
    |
    = note: expected enum `Result<_, _>`
               found enum `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
help: try wrapping the expression in a variant of `Result`
    |
206 |         observed_step(CLOSE_GRANT, || semio_framework_value::RetainedWorkOutcome { result: Ok(owner.maintenance_local_reads_step(CLOSE_GRANT)), work: 1 });
    |                                                                                            +++                                               +
206 |         observed_step(CLOSE_GRANT, || semio_framework_value::RetainedWorkOutcome { result: Err(owner.maintenance_local_reads_step(CLOSE_GRANT)), work: 1 });
    |                                                                                            ++++                                               +
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs:251)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👥️presence/📦️packages/🦀️rust/../../♻️retirement/🧪️tests/🔬️unit/🦀️.rs:251:90
    |
251 | ...} assert!(publication.close_step(grant).unwrap().progress().fits(CLOSE_GRANT)); }
    |                          ^^^^^^^^^^-------
    |                                    ||
    |                                    |expected `usize`, found `ArtifactStoreOneItemGrant`
    |                                    argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🫧️ephemeral/📦️packages/🦀️rust/../../📤️ephemeral-one-item-publication/🦀️.rs:234:12
    |
234 |     pub fn close_step(&mut self,_body:usize,effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_va...
    |            ^^^^^^^^^^
help: provide the argument
    |
251 -     for _ in 0..4096 { if publication.terminal_is_empty() { break; } assert!(publication.close_step(grant).unwrap().progress().fits(CLOSE_GRANT)); }
251 +     for _ in 0..4096 { if publication.terminal_is_empty() { break; } assert!(publication.close_step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).unwrap().progress().fits(CLOSE_GRANT)); }
    |
```
