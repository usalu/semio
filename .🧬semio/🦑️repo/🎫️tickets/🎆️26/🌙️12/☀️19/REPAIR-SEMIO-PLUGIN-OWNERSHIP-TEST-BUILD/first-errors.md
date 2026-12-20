# 🩹 First Errors of `semio-plugin-ownership` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m03 at 2026-12-19T07:16:38Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-plugin-program -p semio-plugin-app-builder -p semio-plugin-ownership -p semio-plugin-peer -p semio-plugin-job-child-vcs -p semio-plugin-job -p semio-plugin-host-configuration -p semio-plugin-job-receiving -p semio-plugin-commit-witness -p semio-os-plugin-registry-schema -p semio-plugin-decl-media -p semio-plugin-decl-staged-form -p semio-plugin-decl-views -p semio-plugin-decl-tool-contract -p semio-plugin-decl-reserved-work -p semio-plugin-decl-original-read -p semio-plugin-decl-projection -p semio-plugin-original-job-ownership -p semio-plugin-decl-tool-records -p semio-plugin-decl-clipboard-staging -p semio-plugin-decl-registry -p semio-plugin-decl-emission -p semio-plugin-decl-app -p semio-plugin-decl-natural-file-media`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏛️ownership/🧱️owner/../⚠️failure/🧪️tests/🦀️.rs:11)

```text
error[E0004]: non-exhaustive patterns: `&original_failure::PluginLifecyclePrimary::Original(_)` not covered
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏛️ownership/🧱️owner/../⚠️failure/🧪️tests/🦀️.rs:11:61
   |
11 | ...->*const u8{match &source.primary{PluginLifecyclePrimary::Fault(fault)=>fault.message.as_ptr(),PluginLifecyclePrimary::Value(erro...
   |                      ^^^^^^^^^^^^^^^ pattern `&original_failure::PluginLifecyclePrimary::Original(_)` not covered
   |
note: `original_failure::PluginLifecyclePrimary` defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏛️ownership/🧱️owner/../⚠️failure/🦀️.rs:9:10
   |
 9 | ...um PluginLifecyclePrimary{Fault(Fault),Value(ValueError),Domain(semio_framework_job::OriginalDomainPrimary),Receiving(semio_framework_job::OriginalReceivingPrimary),NativeSource(semio_framework_job::OriginalNativeReceivingOutcome),Retirement(semio_framework_value::OriginalRetirementFailure),RetirementReceiving(semio_framework_job::OriginalRetirementReceivingPrimary),Original(se...
   |       ^^^^^^^^^^^^^^^^^^^^^^                                                                                                                                                                                                                                                                                                                                                        -------- not covered
   = note: the matched value is of type `&original_failure::PluginLifecyclePrimary`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
11 | fn pointer(source:&PluginLifecycleFailure)->*const u8{match &source.primary{PluginLifecyclePrimary::Fault(fault)=>fault.message.as_ptr(),PluginLifecyclePrimary::Value(error)=>error.message.as_ptr(),PluginLifecyclePrimary::Domain(original)=>original.message().as_ptr(),PluginLifecyclePrimary::Receiving(original)=>original.message().as_ptr(),PluginLifecyclePrimary::NativeSource(original)=>original.message().as_ptr(),PluginLifecyclePrimary::Retirement(original)=>original.primary().or(original.work_refusal()).or(original.receipt_refusal()).expect("retirement cause").message.as_ptr(),PluginLifecyclePrimary::RetirementReceiving(original)=>original.receiving_primary.message.as_ptr(), &original_failure::PluginLifecyclePrimary::Original(_) => todo!()}}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```
