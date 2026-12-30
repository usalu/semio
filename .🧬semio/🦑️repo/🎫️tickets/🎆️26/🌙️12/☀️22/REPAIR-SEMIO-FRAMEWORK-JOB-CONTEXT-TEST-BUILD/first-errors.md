# 🩹 First Errors of `semio-framework-job-context` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:06:58Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-math-sampling-decoding -p semio-framework-math-sampling-vocabulary -p semio-framework-math-sampling-engine -p semio-framework-math-sampling-constraints -p semio-framework-math-sampling-testing -p semio-framework-math-sampling-workspace -p semio-framework-math-rank -p semio-framework-math-dense -p semio-framework-job-park -p semio-framework-job-context-ledger -p semio-framework-job-context -p semio-framework-job-capture -p semio-framework-job-native-encoding -p semio-framework-job-native-decode -p semio-framework-job-testing-caller -p semio-framework-job-context-step -p semio-framework-job-failure -p semio-framework-job-headless -p semio-framework-job-work-grant -p semio-framework-job-scope -p semio-framework-job-worker-authority -p semio-framework-job-worker -p semio-framework-job-owned-text -p semio-framework-job-progress`

## Error 1 (🔨️modules/🧵️job/⏱️context/📦️packages/🦀️rust/../../🧪️tests/📊️native-progress/receiving-floor.rs:33)

```text
error[E0599]: no method named `with_native_receiving_scoped_test` found for mutable reference `&mut StepContext<'_>` in the current scope
   --> 🔨️modules/🧵️job/⏱️context/📦️packages/🦀️rust/../../🧪️tests/📊️native-progress/receiving-floor.rs:33:33
    |
 33 |    let opened=account(cx,|cx|cx.with_native_receiving_scoped_test(&mut out,quote,|native,_,_|{let before=native.actual_work();asser...
    |                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
help: there is a method `with_native_receiving` with a similar name, but with different arguments
   --> 🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/../../../🦀️.rs:178:5
    |
178 |     pub fn with_native_receiving(&mut self,out:&mut Option<OriginalNativeReceivingOutcome>,operation:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant)->Result<(),ValueError>)->Result<bool,OriginalTurnFailure>{
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
