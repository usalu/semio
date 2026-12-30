# Native Name factory executed test route

Static inspection only; no Cargo or test was run. The IFC workspace member package is `semio-s-artifact-stdio-ifc-4x3`; its library root includes `editor`, which includes private `name_cas` and its `#[cfg(test)] mod tests`. The smallest test that actually dispatches the registered Name action and exercises stale revision, foreign instance, valid edit and undo is `editor::name_cas::tests::registered_name_dispatch_fences_revision_and_instance_and_undoes` (the async-test macro supplies the test wrapper). The companion `editor::name_cas::tests::name_command_is_hidden_and_registered_for_only_its_factory` checks declaration and factory registration; it does not replace dispatch execution.

After the owned locked smoke succeeds, use the repository Cargo ingress with the same authenticated workspace, lock, profile and toolchain, selecting the library and exact test, for example:

`repo cargo --store=shared --configuration=release --parallelism=1 -- test --manifest-path <IFC-workspace>/Cargo.toml --locked -p semio-s-artifact-stdio-ifc-4x3 --lib editor::name_cas::tests::registered_name_dispatch_fences_revision_and_instance_and_undoes -- --exact`

Confirm the test harness reports one executed and passed, not zero filtered tests, and retain the managed receipt, source/lock identity and toolchain. The existing `cargo check --lib --tests` only typechecks test code; it does not execute these assertions. This selection is a focused factory dispatch test, not full native release or UI acceptance. The exact test path and command have not been executed in this review.
