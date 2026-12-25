# 🩹 First Errors of `semio-plugin-declared-capture-command-tests` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T10:42:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-child-group-source-retention-laws -p semio-plugin-child-group-authored-laws -p semio-plugin-child-group-wire-laws -p semio-plugin-child-group-publication-laws -p semio-plugin-testing-acceptance -p semio-plugin-surface-carrier-laws -p semio-plugin-surface-fixture -p semio-plugin-original-actor-context -p semio-plugin-guest-contract -p semio-plugin-instance-original-typing -p semio-plugin-instance-initialization -p semio-plugin-native-identity-tests -p semio-plugin-instance-natural-publication -p semio-plugin-instance-close-maintenance -p semio-plugin-instance-stores -p semio-plugin-instance-reserved -p semio-plugin-instance-jobs -p semio-plugin-declared-capture-command-tests -p semio-plugin-declared-capture-tests -p semio-plugin-instance-docs -p semio-plugin-instance-docs-envelope -p semio-plugin-instance-history -p semio-plugin-instance-app -p semio-plugin-instance-dispatch`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🎮️declared-capture-command/../../../../👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs:41)

```text
error[E0063]: missing field `retain_composed_result` in initializer of `OriginalEmissionInput<NativeWindowApp>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🎮️declared-capture-command/../../../../👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs:41:1096
   |
41 | ...act_mutations.as_ptr();let mut input=Some(Input::<App>{verb:"original-emit".into(),meta:ActionMeta{ expected_document_revision:No...
   |                                              ^^^^^^^^^^^^ missing `retain_composed_result`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🎮️declared-capture-command/../../../../👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs:54)

```text
error[E0063]: missing field `retain_composed_result` in initializer of `OriginalEmissionInput<NativeWindowApp>`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🎮️declared-capture-command/../../../../👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs:54:696
   |
54 | ...act_mutations.as_ptr();let mut input=Some(Input::<App>{verb:"original-emit".into(),meta:ActionMeta{ expected_document_revision:No...
   |                                              ^^^^^^^^^^^^ missing `retain_composed_result`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🎮️declared-capture-command/../../../../👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs:168)

```text
error[E0063]: missing field `retain_composed_result` in initializer of `OriginalEmissionInput<NativeWindowApp>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🎮️declared-capture-command/../../../../👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs:168:261
    |
168 | ...f let Some(meta)=meta.take(){close_input(Input::<App>{verb:String::new(),meta,emit:Emit::default()},&mut caller,&mut decoder,g)}...
    |                                             ^^^^^^^^^^^^ missing `retain_composed_result`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🎮️declared-capture-command/../../../../👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs:176)

```text
error[E0063]: missing field `retain_composed_result` in initializer of `OriginalEmissionInput<NativeWindowApp>`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🎮️declared-capture-command/../../../../👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs:176:599
    |
176 | ..._mutations.capacity();let mut input=Some(Input::<App>{verb:law["verb"].as_str().unwrap().to_owned(),meta:ActionMeta{ expected_do...
    |                                             ^^^^^^^^^^^^ missing `retain_composed_result`
```
