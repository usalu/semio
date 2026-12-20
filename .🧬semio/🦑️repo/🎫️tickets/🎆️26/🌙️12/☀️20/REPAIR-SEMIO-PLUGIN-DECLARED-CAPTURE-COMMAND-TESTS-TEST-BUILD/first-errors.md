# 🩹 First Errors of `semio-plugin-declared-capture-command-tests` (tests)

Workspace `Cargo.toml`, revision `tree-20261220T0000`, checked on g1-m17 at 2026-12-20T10:26:07Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-instance-close-maintenance -p semio-plugin-instance-stores -p semio-plugin-instance-reserved -p semio-plugin-instance-jobs -p semio-plugin-declared-capture-command-tests -p semio-plugin-declared-capture-tests -p semio-plugin-instance-docs -p semio-plugin-instance-docs-envelope -p semio-plugin-instance-history -p semio-plugin-instance-app -p semio-plugin-instance-dispatch -p semio-plugin-instance-render -p semio-plugin-instance-surface -p semio-plugin-instance-extension -p semio-plugin-instance-construction -p semio-plugin-instance-commands -p semio-plugin-instance-typed-ops -p semio-plugin-instance-children -p semio-plugin-instance-members -p semio-plugin-retained-command -p semio-plugin-retained-command-operation -p semio-plugin-retained-work -p semio-plugin-retained-command-tests -p semio-plugin-tests-17`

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

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🎮️declared-capture-command/../🧷️declared-capture/native-store.rs:30)

```text
error[E0593]: closure is expected to take 2 arguments, but it takes 3 arguments
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/🧪️tests/🎮️declared-capture-command/../🧷️declared-capture/native-store.rs:30:194
   |
30 | ...e)=semio_os_store_engine_replay::receive(cx,|control,grant,work|native.step_derived_report_replay(owner,grant,control,work,&mut||false))?el...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^--------------------^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |       |                                        |
   |       |                                        takes 3 arguments
   |       expected closure that takes 2 arguments
```
