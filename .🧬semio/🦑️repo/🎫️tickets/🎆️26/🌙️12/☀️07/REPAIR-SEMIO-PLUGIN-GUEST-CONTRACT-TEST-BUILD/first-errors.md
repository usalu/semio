# 🩹 First Errors of `semio-plugin-guest-contract` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:06:41Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-child-group-publication-laws -p semio-plugin-testing-acceptance -p semio-plugin-surface-carrier-laws -p semio-plugin-surface-fixture -p semio-plugin-guest-contract -p semio-plugin-instance-original-typing -p semio-plugin-instance-initialization -p semio-plugin-native-identity-tests -p semio-plugin-instance-natural-publication -p semio-plugin-instance-close-maintenance -p semio-plugin-instance-stores -p semio-plugin-instance-reserved -p semio-plugin-instance-jobs -p semio-plugin-declared-capture-tests -p semio-plugin-instance-docs -p semio-plugin-instance-docs-envelope -p semio-plugin-instance-history -p semio-plugin-instance-app -p semio-plugin-instance-dispatch -p semio-plugin-instance-render -p semio-plugin-instance-surface -p semio-plugin-instance-extension -p semio-plugin-instance-construction -p semio-plugin-instance-commands`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/📤️failure/🧪️tests/🦀️.rs:17)

```text
error[E0433]: cannot find module or crate `semio_os_kernel` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️guest-contract/🎟️original-actor-context/../../⚛️reactor/🎟️context/🌉️call/📤️failure/🧪️tests/🦀️.rs:17:384
   |
17 | ... actual:serde_json::Value=semio_os_kernel::os_pack::pack_rt::decode_wire_value(&bytes).unwrap().into();assert_eq!(actual,expected...
   |                              ^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_os_kernel`
   |
   = help: if you wanted to use a crate named `semio_os_kernel`, use `cargo add semio_os_kernel` to add it to your `Cargo.toml`
help: consider importing this module
   |
 2 + use semio_os_pack::pack_rt;
   |
help: if you import `pack_rt`, refer to it directly
   |
17 -  caller.turn(stock,|cx|{let mut descriptor=descriptor.unwrap();let bytes={let JobOutcomeView::Fault{detail,..}=entry.borrow_failure_outcome(&descriptor).unwrap()else{panic!("original Entry failure view changed")};let mut bytes=Vec::with_capacity(detail.len());for page in 0..detail.page_count(){bytes.extend_from_slice(detail.page(page).unwrap())}bytes};let actual:serde_json::Value=semio_os_kernel::os_pack::pack_rt::decode_wire_value(&bytes).unwrap().into();assert_eq!(actual,expected);let before=cx.retained_progress();let(result,heap)=observe(||cx.with_retained_loan(loan,|same|{let step=descriptor.acknowledge(same.retained_grant()).result.unwrap();same.consume_retained(step.progress())?;same.consume_fuel(1);Ok(())}));result.unwrap();assert_eq!(heap,(0,0));assert_eq!(delta(before,cx.retained_progress()).copied_items,1);assert!(descriptor.is_acknowledged());assert_eq!(observe(||drop(descriptor)).1,(0,0));
17 +  caller.turn(stock,|cx|{let mut descriptor=descriptor.unwrap();let bytes={let JobOutcomeView::Fault{detail,..}=entry.borrow_failure_outcome(&descriptor).unwrap()else{panic!("original Entry failure view changed")};let mut bytes=Vec::with_capacity(detail.len());for page in 0..detail.page_count(){bytes.extend_from_slice(detail.page(page).unwrap())}bytes};let actual:serde_json::Value=pack_rt::decode_wire_value(&bytes).unwrap().into();assert_eq!(actual,expected);let before=cx.retained_progress();let(result,heap)=observe(||cx.with_retained_loan(loan,|same|{let step=descriptor.acknowledge(same.retained_grant()).result.unwrap();same.consume_retained(step.progress())?;same.consume_fuel(1);Ok(())}));result.unwrap();assert_eq!(heap,(0,0));assert_eq!(delta(before,cx.retained_progress()).copied_items,1);assert!(descriptor.is_acknowledged());assert_eq!(observe(||drop(descriptor)).1,(0,0));
   |
```
