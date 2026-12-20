# 🩹 First Errors of `semio-plugin-decl-original-read` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m03 at 2026-12-19T07:16:39Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-plugin-program -p semio-plugin-app-builder -p semio-plugin-ownership -p semio-plugin-peer -p semio-plugin-job-child-vcs -p semio-plugin-job -p semio-plugin-host-configuration -p semio-plugin-job-receiving -p semio-plugin-commit-witness -p semio-os-plugin-registry-schema -p semio-plugin-decl-media -p semio-plugin-decl-staged-form -p semio-plugin-decl-views -p semio-plugin-decl-tool-contract -p semio-plugin-decl-reserved-work -p semio-plugin-decl-original-read -p semio-plugin-decl-projection -p semio-plugin-original-job-ownership -p semio-plugin-decl-tool-records -p semio-plugin-decl-clipboard-staging -p semio-plugin-decl-registry -p semio-plugin-decl-emission -p semio-plugin-decl-app -p semio-plugin-decl-natural-file-media`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/📖️original-read/../🎯️completion-and-owned-context/📖️original-wake-test.rs:48)

```text
error[E0283]: type annotations needed
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/📖️original-read/../🎯️completion-and-owned-context/📖️original-wake-test.rs:48:70
   |
48 |                     let result = receiver.close_step(effect).map_err(Into::into);
   |                                                                      ^^^^^^^^^^ cannot infer type of the type parameter `T` declared on the trait `Into`
   |
   = note: the type must implement `Into<OriginalTurnPrimary>`
note: required by a bound in `close_original_source_effect_step`
  --> 🧰️framework/🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/../../../../♻️retirement/🎟️context/🦀️.rs:54:44
   |
54 | ...ce_effect_step<E:Into<crate::OriginalTurnPrimary>>(cx:&mut StepContext<'_>,demand:RetirementDemand,advance:impl FnOnce(&mut semio...
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ required by this bound in `close_original_source_effect_step`
help: consider specifying a concrete type for the type parameter `T`
   |
48 |                     let result = receiver.close_step(effect).map_err(Into::</* Type */>::into);
   |                                                                          ++++++++++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/📖️original-read/../🎯️completion-and-owned-context/📖️original-session.rs:759)

```text
error[E0599]: no method named `is_none` found for enum `Result<T, E>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/📖️original-read/../🎯️completion-and-owned-context/📖️original-session.rs:759:67
    |
759 |         assert!(registry.accept_document_original(*req,&mut late).is_none());
    |                                                                   ^^^^^^^
    |
note: the method `is_none` exists on the type `std::option::Option<Waker>`
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/option.rs:682:5
    |
682 |     pub const fn is_none(&self) -> bool {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: consider using `Result::expect` to unwrap the `std::option::Option<Waker>` value, panicking if the value is a `Result::Err`
    |
759 |         assert!(registry.accept_document_original(*req,&mut late).expect("REASON").is_none());
    |                                                                  +++++++++++++++++
help: there is a method `is_ok` with a similar name
    |
759 -         assert!(registry.accept_document_original(*req,&mut late).is_none());
759 +         assert!(registry.accept_document_original(*req,&mut late).is_ok());
    |
```
