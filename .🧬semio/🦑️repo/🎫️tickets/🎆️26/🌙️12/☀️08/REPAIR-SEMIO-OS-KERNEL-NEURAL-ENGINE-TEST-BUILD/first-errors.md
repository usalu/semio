# 🩹 First Errors of `semio-os-kernel-neural-engine` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T11:30:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-kernel-db-artifact-contract -p semio-os-kernel-db-fault-testing -p semio-os-kernel-neural-engine-budgeted -p semio-os-kernel-neural-engine-registry -p semio-os-kernel-neural-engine -p semio-os-kernel-neural-engine-model -p semio-os-extension -p semio-os-semio -p semio-os-host-space -p semio-framework-artifact-space-collection -p semio-framework-artifact-space-space -p semio-os-space-testing-sqlite-preflight -p semio-os-space-testing-sqlite-oracle -p semio-os-space-testing-sqlite-native-caller -p semio-os-space-sqlite-cells -p semio-os-list-delta -p semio-os-identity -p semio-os-host-codec-abi -p semio-os -p semio-os-host-workflow -p semio-os-host-media-raster -p semio-os-host-registry -p semio-os-component -p semio-os-host-instance`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🔀️wire-channel-and-collect-laws/🦀️.rs:58)

```text
error[E0061]: this function takes 5 arguments but 4 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🔀️wire-channel-and-collect-laws/🦀️.rs:58:21
    |
 58 |     let Ok(input) = collect_neuron_input(&tree, &outputs, "add", None) else { panic!("fixed ports collect") };
    |                     ^^^^^^^^^^^^^^^^^^^^------------------------------ argument #5 of type `&dyn for<'a> Fn(&'a str) -> bool` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🦀️.rs:627:4
    |
627 | fn collect_neuron_input(tree: &Tree, outputs: &HistoryFoldIndex<String, Dictionary>, neuron_id: &str, operator_info: Option<&OperatorInfo>, catches: &dyn Fn(&str) -> bool) -...
    |    ^^^^^^^^^^^^^^^^^^^^                                                                                                                     ------------------------------
help: provide the argument
    |
 58 |     let Ok(input) = collect_neuron_input(&tree, &outputs, "add", None, /* &dyn for<'a> Fn(&'a str) -> bool */) else { panic!("fixed ports collect") };
    |                                                                      ++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🔀️wire-channel-and-collect-laws/🦀️.rs:90)

```text
error[E0061]: this function takes 5 arguments but 4 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🔀️wire-channel-and-collect-laws/🦀️.rs:90:21
    |
 90 |     let Ok(input) = collect_neuron_input(&tree, &outputs, "merge", Some(&operator)) else { panic!("variadic slots collect") };
    |                     ^^^^^^^^^^^^^^^^^^^^------------------------------------------- argument #5 of type `&dyn for<'a> Fn(&'a str) -> bool` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🦀️.rs:627:4
    |
627 | fn collect_neuron_input(tree: &Tree, outputs: &HistoryFoldIndex<String, Dictionary>, neuron_id: &str, operator_info: Option<&OperatorInfo>, catches: &dyn Fn(&str) -> bool) -...
    |    ^^^^^^^^^^^^^^^^^^^^                                                                                                                     ------------------------------
help: provide the argument
    |
 90 |     let Ok(input) = collect_neuron_input(&tree, &outputs, "merge", Some(&operator), /* &dyn for<'a> Fn(&'a str) -> bool */) else { panic!("variadic slots collect") };
    |                                                                                   ++++++++++++++++++++++++++++++++++++++++
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗂️cached-evaluation-laws/🦀️.rs:17)

```text
error[E0061]: this function takes 5 arguments but 4 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🗂️cached-evaluation-laws/🦀️.rs:17:21
    |
 17 |     let Ok(input) = collect_neuron_input(&tree, &HistoryFoldIndex::new(), "get", Some(&operator)) else { panic!("defaults collect") };
    |                     ^^^^^^^^^^^^^^^^^^^^--------------------------------------------------------- argument #5 of type `&dyn for<'a> Fn(&'a str) -> bool` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🦀️.rs:627:4
    |
627 | fn collect_neuron_input(tree: &Tree, outputs: &HistoryFoldIndex<String, Dictionary>, neuron_id: &str, operator_info: Option<&OperatorInfo>, catches: &dyn Fn(&str) -> bool) -...
    |    ^^^^^^^^^^^^^^^^^^^^                                                                                                                     ------------------------------
help: provide the argument
    |
 17 |     let Ok(input) = collect_neuron_input(&tree, &HistoryFoldIndex::new(), "get", Some(&operator), /* &dyn for<'a> Fn(&'a str) -> bool */) else { panic!("defaults collect") };
    |                                                                                                 ++++++++++++++++++++++++++++++++++++++++
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/📚️cardinality-and-schema-component-laws/🦀️.rs:40)

```text
error[E0061]: this function takes 5 arguments but 4 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/📚️cardinality-and-schema-component-laws/🦀️.rs:40:28
    |
 40 |     let Err(mut refused) = collect_neuron_input(&tree, &outputs, "size", Some(&operator)) else { panic!("a mixed list is refused") };
    |                            ^^^^^^^^^^^^^^^^^^^^------------------------------------------ argument #5 of type `&dyn for<'a> Fn(&'a str) -> bool` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust/../../🦀️.rs:627:4
    |
627 | fn collect_neuron_input(tree: &Tree, outputs: &HistoryFoldIndex<String, Dictionary>, neuron_id: &str, operator_info: Option<&OperatorInfo>, catches: &dyn Fn(&str) -> bool) -...
    |    ^^^^^^^^^^^^^^^^^^^^                                                                                                                     ------------------------------
help: provide the argument
    |
 40 |     let Err(mut refused) = collect_neuron_input(&tree, &outputs, "size", Some(&operator), /* &dyn for<'a> Fn(&'a str) -> bool */) else { panic!("a mixed list is refused") };
    |                                                                                         ++++++++++++++++++++++++++++++++++++++++
```
