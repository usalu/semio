# 🩹 First Errors of `semio-plugin-original-turn-output` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-m20 at 2026-12-24T10:05:34Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-plugin-tool-run-turns -p semio-plugin-operation -p semio-plugin-store-stage-laws -p semio-plugin-store-lifecycle -p semio-plugin-reactor-tasks -p semio-plugin-original-turn-output -p semio-plugin-reactor-context -p semio-plugin-runtime-instances -p semio-plugin-runtime-exchange -p semio-plugin-runtime-ops-raw-media -p semio-plugin-runtime-ops-document -p semio-plugin-runtime-ops -p semio-plugin-runtime-ops-surface -p semio-plugin-runtime-ops-wire -p semio-plugin-reactor-jobs -p semio-plugin-reactor-surfaces -p semio-plugin-reactor-core -p semio-plugin-reactor-lifecycle -p semio-plugin-reactor-receiving-source -p semio-plugin-reactor-staged-forms -p semio-plugin-reactor-receiving-completed -p semio-plugin-reactor-turn -p semio-plugin-reactor-extension-ingress -p semio-plugin-reactor-turn-tests`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🌀️turn-result.rs:494)

```text
error[E0433]: cannot find module or crate `semio_framework` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🌀️turn-result.rs:494:21
    |
494 |         let effect: semio_framework::kernel::Effect = serde_json::from_value(wire.clone()).expect("base64 text");
    |                     ^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework`
    |
help: there is a crate or module with a similar name
    |
494 |         let effect: semio_framework_job::kernel::Effect = serde_json::from_value(wire.clone()).expect("base64 text");
    |                                    ++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🌀️turn-result.rs:499)

```text
error[E0433]: cannot find module or crate `semio_framework` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🌀️turn-result.rs:499:42
    |
499 |         assert!(serde_json::from_value::<semio_framework::kernel::Effect>(array).is_err());
    |                                          ^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework`
    |
help: there is a crate or module with a similar name
    |
499 |         assert!(serde_json::from_value::<semio_framework_job::kernel::Effect>(array).is_err());
    |                                                         ++++
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🌀️turn-result.rs:495)

```text
error[E0433]: cannot find module or crate `semio_framework` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🌀️turn-result.rs:495:35
    |
495 |         assert!(matches!(&effect, semio_framework::kernel::Effect::SendMessage { payload, .. } if payload == &[1, 2, 3, 255]));
    |                                   ^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework`
    |
help: there is a crate or module with a similar name
    |
495 |         assert!(matches!(&effect, semio_framework_job::kernel::Effect::SendMessage { payload, .. } if payload == &[1, 2, 3, 255]));
    |                                                  ++++
help: consider importing one of these items
    |
441 +     use crate::inline_turn_result::Effect;
    |
441 +     use semio_framework_kernel::Effect;
    |
441 +     use semio_framework_value::native_decoding::owned::machine::Effect;
    |
help: if you import `Effect`, refer to it directly
    |
495 -         assert!(matches!(&effect, semio_framework::kernel::Effect::SendMessage { payload, .. } if payload == &[1, 2, 3, 255]));
495 +         assert!(matches!(&effect, Effect::SendMessage { payload, .. } if payload == &[1, 2, 3, 255]));
    |
```
