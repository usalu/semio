# 🩹 First Errors of `semio-plugin-publication-mounted` (tests)

Workspace `Cargo.toml`, revision `tree-20261221T1200`, checked on g1-server at 2026-12-21T22:59:40Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-interpreter-fixtures -p semio-plugin-interpreter-core-laws -p semio-plugin-composition-emission -p semio-plugin-composition-publication -p semio-plugin-publication-mounted -p semio-plugin-publication-mounted-tests -p semio-plugin-extension -p semio-plugin-declared-verdict -p semio-plugin-testing-caller -p semio-plugin-testing-laws -p semio-plugin-testing-instance-laws -p semio-plugin-testing-fixtures-publication -p semio-plugin-testing-fixtures -p semio-plugin-child-group-source-retention-laws -p semio-plugin-child-group-authored-laws -p semio-plugin-child-group-wire-laws -p semio-plugin-child-group-publication-laws -p semio-plugin-testing-acceptance -p semio-plugin-surface-carrier-laws -p semio-plugin-surface-fixture -p semio-plugin-guest-contract -p semio-plugin-instance-original-typing -p semio-plugin-instance-initialization -p semio-plugin-native-identity-tests`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧾️receipt/📦️group/👤️member/🧪️tests/🦀️.rs:31)

```text
error[E0425]: cannot find type `NativeRetirementDecodeControl` in crate `semio_framework_job`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧾️receipt/📦️group/👤️member/🧪️tests/🦀️.rs:31:71
    |
 31 | ...f, _: &mut semio_framework_job::NativeRetirementDecodeControl<'_, '_>, _: usize, _: RetainedCloneGrant) -> semio_framework_value...
    |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `semio_framework_job`
    |
help: consider importing one of these structs
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/🧾️receipt/📦️group/🦀️.rs:253:18
    |
253 | pub mod member { use crate::store::one_item_publication::NativeRetirementDecodeControl;
    |                  ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
253 | pub mod member { use semio_framework_value::native_decoding::NativeRetirementDecodeControl;
    |                  ++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
253 | pub mod member { use semio_os_kernel::one_item_publication::NativeRetirementDecodeControl;
    |                  +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
help: if you import `NativeRetirementDecodeControl`, refer to it directly
    |
 31 -     fn close_receiving_native(&mut self, _: &mut semio_framework_job::NativeRetirementDecodeControl<'_, '_>, _: usize, _: RetainedCloneGrant) -> semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress, semio_framework_value::OriginalReceivingPrimary> { semio_framework_value::RetainedWorkOutcome { result: Ok(Default::default()), work: 0 } }
 31 +     fn close_receiving_native(&mut self, _: &mut NativeRetirementDecodeControl<'_, '_>, _: usize, _: RetainedCloneGrant) -> semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress, semio_framework_value::OriginalReceivingPrimary> { semio_framework_value::RetainedWorkOutcome { result: Ok(Default::default()), work: 0 } }
    |
```
