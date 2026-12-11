# 🩹 First Errors of `semio-s-plugin-wfc-engine-job` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T01:49:07Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/Cargo.toml --jobs 1 -p semio-s-plugin-wfc-engine-foundation -p semio-s-plugin-wfc-engine-job -p semio-s-plugin-wfc-engine -p semio-s-plugin-wfc-engine-solve -p semio-s-plugin-wfc-engine-kernel -p semio-s-plugin-wfc-engine-lattice -p semio-s-plugin-wfc-engine-oracle -p semio-s-wfc-sqlite-bitmap`

## Error 1 (⚙️engine/💼️job/📦️packages/🦀️rust/../../../💼️job/📤️publication/🧪️tests/🔬️unit/🦀️.rs:39)

```text
error[E0425]: cannot find type `InteractiveJobCloseStep` in this scope
  --> ⚙️engine/💼️job/📦️packages/🦀️rust/../../../💼️job/📤️publication/🧪️tests/🔬️unit/🦀️.rs:39:66
   |
39 |     fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
   |                                                                  ^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
   |
help: consider importing one of these enums
   |
 3 + use crate::job::InteractiveJobCloseStep;
   |
 3 + use semio_framework_job::InteractiveJobCloseStep;
   |
```

## Error 2 (⚙️engine/💼️job/📦️packages/🦀️rust/../../../💼️job/📤️publication/🧪️tests/🔬️unit/🦀️.rs:146)

```text
error[E0433]: cannot find type `InteractiveJobCloseStep` in this scope
   --> ⚙️engine/💼️job/📦️packages/🦀️rust/../../../💼️job/📤️publication/🧪️tests/🔬️unit/🦀️.rs:146:19
    |
146 | ...   if let Ok(InteractiveJobCloseStep::Pending { progress }) = driver.turn(|cx| cx.with_retained_loan(grant, |same| publication.c...
    |                 ^^^^^^^^^^^^^^^^^^^^^^^ use of undeclared type `InteractiveJobCloseStep`
    |
help: consider importing one of these enums
    |
  3 + use crate::job::InteractiveJobCloseStep;
    |
  3 + use semio_framework_job::InteractiveJobCloseStep;
    |
```

## Error 3 (⚙️engine/💼️job/📦️packages/🦀️rust/../../../💼️job/📤️publication/🧪️tests/🔬️unit/🦀️.rs:152)

```text
error[E0433]: cannot find type `InteractiveJobCloseStep` in this scope
   --> ⚙️engine/💼️job/📦️packages/🦀️rust/../../../💼️job/📤️publication/🧪️tests/🔬️unit/🦀️.rs:152:22
    |
152 |     assert_eq!(zero, InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress::default() });
    |                      ^^^^^^^^^^^^^^^^^^^^^^^ use of undeclared type `InteractiveJobCloseStep`
    |
help: consider importing one of these enums
    |
  3 + use crate::job::InteractiveJobCloseStep;
    |
  3 + use semio_framework_job::InteractiveJobCloseStep;
    |
```

## Error 4 (⚙️engine/💼️job/📦️packages/🦀️rust/../../../💼️job/📤️publication/🧪️tests/🔬️unit/🦀️.rs:32)

```text
error: captured variable cannot escape `FnMut` closure body
  --> ⚙️engine/💼️job/📦️packages/🦀️rust/../../../💼️job/📤️publication/🧪️tests/🔬️unit/🦀️.rs:32:13
   |
25 |     fn step<'job>(&'job mut self, cx: &mut StepContext<'_>, _: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framew...
   |                   -------------- variable defined here
26 |         semio_framework_job::InteractiveJobStep::from_callback((|| {
   |                                                                  - inferred to be a `FnMut` closure
27 |             if self.publication.as_ref().is_some_and(|publication| publication.needs_retirement()) {
   |                ---- variable captured here
...
32 |             self.publication.as_mut().expect("live publication").poll(cx)
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ returns a reference to a captured variable which escapes the closure body
   |
   = note: `FnMut` closures only have access to their captured variables while they are executing...
   = note: ...therefore, they cannot allow references to captured variables to escape
```
