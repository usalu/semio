# 🩹 First Errors of `semio-plugin-decl-views` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:27:30Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-job-child-vcs -p semio-plugin-job -p semio-plugin-host-configuration -p semio-plugin-job-receiving -p semio-os-plugin-registry-schema -p semio-plugin-decl-media -p semio-plugin-decl-staged-form -p semio-plugin-decl-views -p semio-plugin-decl-tool-contract -p semio-plugin-original-job-ownership -p semio-plugin-decl-clipboard-staging -p semio-plugin-decl-registry -p semio-plugin-decl-emission -p semio-plugin-decl-app -p semio-plugin-decl-natural-file-media -p semio-plugin-decl-app-tests -p semio-plugin-decl-views-child-tests -p semio-plugin-decl-surface -p semio-plugin-decl-child-row -p semio-plugin -p semio-plugin-interaction -p semio-plugin-host-effects -p semio-plugin-host-guest-runtime -p semio-plugin-host-imports`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../../🫧️transient/♻️retirement/🧪️tests/🔬️unit/🦀️.rs:7)

```text
error[E0425]: cannot find type `RetainedCloneGrant` in this scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../../🫧️transient/♻️retirement/🧪️tests/🔬️unit/🦀️.rs:7:53
  |
7 | fn funded(demand: RetirementDemand, copy: usize) -> RetainedCloneGrant {
  |                                                     ^^^^^^^^^^^^^^^^^^ not found in this scope
  |
help: consider importing one of these structs
  |
1 + use crate::RetainedCloneGrant;
  |
1 + use semio_framework::RetainedCloneGrant;
  |
1 + use semio_framework_job::RetainedCloneGrant;
  |
1 + use semio_framework_value::RetainedCloneGrant;
  |
  = and 2 other candidates
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../../🫧️transient/♻️retirement/🧪️tests/🔬️unit/🦀️.rs:8)

```text
error[E0422]: cannot find struct, variant or union type `RetainedCloneGrant` in this scope
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../../🫧️transient/♻️retirement/🧪️tests/🔬️unit/🦀️.rs:8:5
  |
8 |     RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes.max(copy), ..plugin_demand_grant(demand) }
  |     ^^^^^^^^^^^^^^^^^^ not found in this scope
  |
help: consider importing one of these structs
  |
1 + use crate::RetainedCloneGrant;
  |
1 + use semio_framework::RetainedCloneGrant;
  |
1 + use semio_framework_job::RetainedCloneGrant;
  |
1 + use semio_framework_value::RetainedCloneGrant;
  |
  = and 2 other candidates
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../../🫧️transient/♻️retirement/🧪️tests/🔬️unit/🦀️.rs:19)

```text
error[E0422]: cannot find struct, variant or union type `RetainedCloneGrant` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../../🫧️transient/♻️retirement/🧪️tests/🔬️unit/🦀️.rs:19:20
   |
19 |     let unfunded = RetainedCloneGrant { maximum_items: 0, ..funded(disposer.retirement_demands(&owner, maximum_bytes).expect("quoted...
   |                    ^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing one of these structs
   |
 1 + use crate::RetainedCloneGrant;
   |
 1 + use semio_framework::RetainedCloneGrant;
   |
 1 + use semio_framework_job::RetainedCloneGrant;
   |
 1 + use semio_framework_value::RetainedCloneGrant;
   |
   = and 2 other candidates
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../../🫧️transient/♻️retirement/🧪️tests/🔬️unit/🦀️.rs:22)

```text
error[E0433]: cannot find type `RetainedCloneProgress` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../../🫧️transient/♻️retirement/🧪️tests/🔬️unit/🦀️.rs:22:64
   |
22 |         PluginLifecycleStep::Progress(progress) if progress == RetainedCloneProgress::default() => progress.copied_items,
   |                                                                ^^^^^^^^^^^^^^^^^^^^^ use of undeclared type `RetainedCloneProgress`
   |
help: consider importing one of these structs
   |
 1 + use crate::RetainedCloneProgress;
   |
 1 + use semio_framework_job::RetainedCloneProgress;
   |
 1 + use semio_framework_value::RetainedCloneProgress;
   |
 1 + use semio_framework_value_persistent::RetainedCloneProgress;
   |
   = and 1 other candidate
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../🪆️child/🛬️lifted/👁️read/🦀️.rs:92)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../🪆️child/🛬️lifted/👁️read/🦀️.rs:92:68
   |
92 |   for _ in 0..8{if retirement.terminal_is_empty(){break}retirement.step(grant).expect("bounded alias return");}
   |                                                                    ^^^^-------
   |                                                                        ||
   |                                                                        |expected `usize`, found `RetainedCloneGrant`
   |                                                                        argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../🪆️child/🛬️lifted/👁️read/🦀️.rs:45:9
   |
45 |  pub fn step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,RetirementPollExit>{
   |         ^^^^           ---------- ----------------------------------------
help: provide the argument
   |
92 -   for _ in 0..8{if retirement.terminal_is_empty(){break}retirement.step(grant).expect("bounded alias return");}
92 +   for _ in 0..8{if retirement.terminal_is_empty(){break}retirement.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */).expect("bounded alias return");}
   |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../🪆️child/🛬️lifted/👁️read/🦀️.rs:92)

```text
error[E0277]: `semio_framework_value::RetirementPollExit` doesn't implement `std::fmt::Debug`
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../🪆️child/🛬️lifted/👁️read/🦀️.rs:92:80
     |
  92 |   for _ in 0..8{if retirement.terminal_is_empty(){break}retirement.step(grant).expect("bounded alias return");}
     |                                                                                ^^^^^^ the trait `std::fmt::Debug` is not implemented for `semio_framework_value::RetirementPollExit`
     |
note: required by a bound in `Result::<T, E>::expect`
    --> /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/core/src/result.rs:1179:12
     |
1177 |     pub fn expect(self, msg: &str) -> T
     |            ------ required by a bound in this associated function
1178 |     where
1179 |         E: fmt::Debug,
     |            ^^^^^^^^^^ required by this bound in `Result::<T, E>::expect`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../🪆️child/📖️read/../🎯️editor/📨️command/🧪️tests.rs:23)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../🪆️child/📖️read/../🎯️editor/📨️command/🧪️tests.rs:23:195
   |
23 | ..."{admission.take_output(&mut output,exact(d))}else{admission.advance(exact(d))};assert!(result.work<=1);let p=result.result.unwra...
   |                -----------             ^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                |
   |                arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🎟️admission/🦀️.rs:82:9
   |
82 |  pub fn take_output(&mut self,output:&mut Option<RetainedCloneSource<T,A>>,effect:&mut crate::RetainedAllocationEffect<'_>)->Retaine...
   |         ^^^^^^^^^^^
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../🪆️child/📖️read/../🎯️editor/📨️command/🧪️tests.rs:23)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/../🪆️child/📖️read/../🎯️editor/📨️command/🧪️tests.rs:23:228
   |
23 | ...(d))}else{admission.advance(exact(d))};assert!(result.work<=1);let p=result.result.unwrap().progress();((),p)});assert!(turn+1<10...
   |                        ------- ^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                        |
   |                        arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../🎟️admission/🦀️.rs:53:9
   |
53 |  pub fn advance(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
   |         ^^^^^^^
```
