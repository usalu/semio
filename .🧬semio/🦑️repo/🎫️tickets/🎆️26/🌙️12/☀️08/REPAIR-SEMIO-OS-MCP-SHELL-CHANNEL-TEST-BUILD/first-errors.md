# 🩹 First Errors of `semio-os-mcp-shell-channel` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T08:44:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-infinite-board-dag-model -p semio-os-infinite-board-dag-host -p semio-os-infinite-directed-presentation -p semio-os-infinite-board-schema -p semio-os-infinite -p semio-framework-artifact-infinite-dag-vcs -p semio-framework-artifact-infinite-dag -p semio-os-mcp-plugin-runtime -p semio-os-mcp-hub-remote -p semio-os-mcp-inference-hub -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:195)

```text
error[E0599]: no method named `expect_err` found for opaque type `impl Future<Output = Result<Vec<AppFrame>, semio_os_mcp_port::channel_port::Fault>>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:195:68
    |
195 |     let fault = channel.exchange(0, vec![AppCommand::ReadHistory]).expect_err("the shell is gone");
    |                                                                    ^^^^^^^^^^
    |
help: consider `await`ing on the `Future` and calling the method on its `Output`
    |
195 |     let fault = channel.exchange(0, vec![AppCommand::ReadHistory]).await.expect_err("the shell is gone");
    |                                                                    ++++++
help: there is a method `inspect_err` with a similar name
    |
195 -     let fault = channel.exchange(0, vec![AppCommand::ReadHistory]).expect_err("the shell is gone");
195 +     let fault = channel.exchange(0, vec![AppCommand::ReadHistory]).inspect_err("the shell is gone");
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:210)

```text
error[E0599]: no method named `expect_err` found for opaque type `impl Future<Output = Result<Vec<AppFrame>, semio_os_mcp_port::channel_port::Fault>>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:210:68
    |
210 |     let fault = channel.exchange(0, vec![AppCommand::ReadHistory]).expect_err("no instances");
    |                                                                    ^^^^^^^^^^
    |
help: consider `await`ing on the `Future` and calling the method on its `Output`
    |
210 |     let fault = channel.exchange(0, vec![AppCommand::ReadHistory]).await.expect_err("no instances");
    |                                                                    ++++++
help: there is a method `inspect_err` with a similar name
    |
210 -     let fault = channel.exchange(0, vec![AppCommand::ReadHistory]).expect_err("no instances");
210 +     let fault = channel.exchange(0, vec![AppCommand::ReadHistory]).inspect_err("no instances");
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:242)

```text
error[E0599]: no method named `expect_err` found for opaque type `impl Future<Output = Result<Vec<AppFrame>, semio_os_mcp_port::channel_port::Fault>>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:242:69
    |
242 |     let fault = channel.exchange(0, vec![AppCommand::ReadArtifact]).expect_err("nothing answers");
    |                                                                     ^^^^^^^^^^
    |
help: consider `await`ing on the `Future` and calling the method on its `Output`
    |
242 |     let fault = channel.exchange(0, vec![AppCommand::ReadArtifact]).await.expect_err("nothing answers");
    |                                                                     ++++++
help: there is a method `inspect_err` with a similar name
    |
242 -     let fault = channel.exchange(0, vec![AppCommand::ReadArtifact]).expect_err("nothing answers");
242 +     let fault = channel.exchange(0, vec![AppCommand::ReadArtifact]).inspect_err("nothing answers");
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:258)

```text
error[E0599]: no method named `expect_err` found for opaque type `impl Future<Output = Result<Vec<AppFrame>, semio_os_mcp_port::channel_port::Fault>>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:258:68
    |
258 |     let fault = channel.exchange(0, vec![AppCommand::ReadHistory]).expect_err("nothing ever answers");
    |                                                                    ^^^^^^^^^^
    |
help: consider `await`ing on the `Future` and calling the method on its `Output`
    |
258 |     let fault = channel.exchange(0, vec![AppCommand::ReadHistory]).await.expect_err("nothing ever answers");
    |                                                                    ++++++
help: there is a method `inspect_err` with a similar name
    |
258 -     let fault = channel.exchange(0, vec![AppCommand::ReadHistory]).expect_err("nothing ever answers");
258 +     let fault = channel.exchange(0, vec![AppCommand::ReadHistory]).inspect_err("nothing ever answers");
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:285)

```text
error[E0599]: no method named `expect_err` found for opaque type `impl Future<Output = Result<Vec<AppFrame>, semio_os_mcp_port::channel_port::Fault>>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:285:69
    |
285 |     let fault = channel.exchange(0, vec![AppCommand::ReadArtifact]).expect_err("nothing answers");
    |                                                                     ^^^^^^^^^^
    |
help: consider `await`ing on the `Future` and calling the method on its `Output`
    |
285 |     let fault = channel.exchange(0, vec![AppCommand::ReadArtifact]).await.expect_err("nothing answers");
    |                                                                     ++++++
help: there is a method `inspect_err` with a similar name
    |
285 -     let fault = channel.exchange(0, vec![AppCommand::ReadArtifact]).expect_err("nothing answers");
285 +     let fault = channel.exchange(0, vec![AppCommand::ReadArtifact]).inspect_err("nothing answers");
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:307)

```text
error[E0599]: no method named `expect_err` found for opaque type `impl Future<Output = Result<Vec<AppFrame>, semio_os_mcp_port::channel_port::Fault>>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:307:69
    |
307 |     let fault = channel.exchange(0, vec![AppCommand::ReadArtifact]).expect_err("two candidates");
    |                                                                     ^^^^^^^^^^
    |
help: consider `await`ing on the `Future` and calling the method on its `Output`
    |
307 |     let fault = channel.exchange(0, vec![AppCommand::ReadArtifact]).await.expect_err("two candidates");
    |                                                                     ++++++
help: there is a method `inspect_err` with a similar name
    |
307 -     let fault = channel.exchange(0, vec![AppCommand::ReadArtifact]).expect_err("two candidates");
307 +     let fault = channel.exchange(0, vec![AppCommand::ReadArtifact]).inspect_err("two candidates");
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:317)

```text
error[E0599]: no method named `expect_err` found for opaque type `impl Future<Output = Result<Vec<AppFrame>, semio_os_mcp_port::channel_port::Fault>>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:317:619
    |
317 | ...tifact_document:None,cancel:InferenceCancel::default()})]).expect_err("inference is refused");
    |                                                               ^^^^^^^^^^
    |
help: consider `await`ing on the `Future` and calling the method on its `Output`
    |
317 |     let fault = channel.exchange(0, vec![AppCommand::Infer(InferCommand{plugin_id:"neutral".into(),artifact_kind:"test.neutral.record".into(),inference_schema:"test.neutral.record.compute".into(),document_generation:3,retained_policy:semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:3,maximum_capacity_bytes:129,maximum_release_bytes:4096,maximum_depth:2},revision:7,cancellation_id:"original shell refusal cancellation".into(),work_units:11,maximum_elapsed_milliseconds:13,canonical_payload:Vec::new(),artifact_id:String::new(),artifact_document:None,cancel:InferenceCancel::default()})]).await.expect_err("inference is refused");
    |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           ++++++
help: there is a method `inspect_err` with a similar name
    |
317 -     let fault = channel.exchange(0, vec![AppCommand::Infer(InferCommand{plugin_id:"neutral".into(),artifact_kind:"test.neutral.record".into(),inference_schema:"test.neutral.record.compute".into(),document_generation:3,retained_policy:semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:3,maximum_capacity_bytes:129,maximum_release_bytes:4096,maximum_depth:2},revision:7,cancellation_id:"original shell refusal cancellation".into(),work_units:11,maximum_elapsed_milliseconds:13,canonical_payload:Vec::new(),artifact_id:String::new(),artifact_document:None,cancel:InferenceCancel::default()})]).expect_err("inference is refused");
317 +     let fault = channel.exchange(0, vec![AppCommand::Infer(InferCommand{plugin_id:"neutral".into(),artifact_kind:"test.neutral.record".into(),inference_schema:"test.neutral.record.compute".into(),document_generation:3,retained_policy:semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:3,maximum_capacity_bytes:129,maximum_release_bytes:4096,maximum_depth:2},revision:7,cancellation_id:"original shell refusal cancellation".into(),work_units:11,maximum_elapsed_milliseconds:13,canonical_payload:Vec::new(),artifact_id:String::new(),artifact_document:None,cancel:InferenceCancel::default()})]).inspect_err("inference is refused");
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:326)

```text
error[E0599]: no method named `expect_err` found for opaque type `impl Future<Output = Result<Vec<AppFrame>, semio_os_mcp_port::channel_port::Fault>>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/../../../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:326:94
    |
326 |     let fault = channel.exchange(0, vec![AppCommand::ReadHistory, AppCommand::ReadArtifact]).expect_err("two commands");
    |                                                                                              ^^^^^^^^^^
    |
help: consider `await`ing on the `Future` and calling the method on its `Output`
    |
326 |     let fault = channel.exchange(0, vec![AppCommand::ReadHistory, AppCommand::ReadArtifact]).await.expect_err("two commands");
    |                                                                                              ++++++
help: there is a method `inspect_err` with a similar name
    |
326 -     let fault = channel.exchange(0, vec![AppCommand::ReadHistory, AppCommand::ReadArtifact]).expect_err("two commands");
326 +     let fault = channel.exchange(0, vec![AppCommand::ReadHistory, AppCommand::ReadArtifact]).inspect_err("two commands");
    |
```
