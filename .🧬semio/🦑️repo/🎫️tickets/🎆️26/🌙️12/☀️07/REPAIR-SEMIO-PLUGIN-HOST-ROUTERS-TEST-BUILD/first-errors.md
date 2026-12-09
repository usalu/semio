# 🩹 First Errors of `semio-plugin-host-routers` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:41:43Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-host -p semio-plugin-host-post-turn-relay -p semio-plugin-host-source-json -p semio-plugin-host-codec -p semio-plugin-host-poll-session -p semio-plugin-host-poll-events -p semio-plugin-host-poll -p semio-plugin-host-wake-root -p semio-plugin-host-wake-driver -p semio-plugin-host-wake -p semio-plugin-host-wit -p semio-plugin-host-engine -p semio-plugin-host-operation -p semio-plugin-host-test-component -p semio-plugin-host-test-component-refusal -p semio-plugin-host-guest-laws -p semio-plugin-host-routers -p semio-plugin-host-shard -p semio-plugin-host-process-transport -p semio-plugin-host-shard-laws -p semio-plugin-host-shard-executor -p semio-plugin-component-receipt -p semio-plugin-describe -p semio-plugin-document-media`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️plugin-graph/🦀️.rs:11)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️plugin-graph/🦀️.rs:11:16
   |
11 |         label: plugin_id.to_string(),
   |                ^^^^^^^^^^^^^^^^^^^^^ expected `LocalizedLabel`, found `String`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️app-router/🦀️.rs:85)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️app-router/🦀️.rs:85:26
   |
85 |         label: plugin_id.into(),
   |                          ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
   |
   = note: required for `&str` to implement `Into<LocalizedLabel>`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️opening-resolver/🦀️.rs:14)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️opening-resolver/🦀️.rs:14:30
   |
14 |                 label: "cad".into(),
   |                              ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
   |
   = note: required for `&str` to implement `Into<LocalizedLabel>`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️opening-resolver/🦀️.rs:34)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️opening-resolver/🦀️.rs:34:31
   |
34 |                 label: "norm".into(),
   |                               ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
   |
   = note: required for `&str` to implement `Into<LocalizedLabel>`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️opening-resolver/🦀️.rs:63)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️opening-resolver/🦀️.rs:63:30
   |
63 |                 label: "cad".into(),
   |                              ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
   |
   = note: required for `&str` to implement `Into<LocalizedLabel>`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️opening-resolver/🦀️.rs:92)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️opening-resolver/🦀️.rs:92:30
   |
92 |                 label: "cad".into(),
   |                              ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
   |
   = note: required for `&str` to implement `Into<LocalizedLabel>`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️opening-resolver/🦀️.rs:112)

```text
error[E0277]: the trait bound `LocalizedLabel: From<&str>` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🧭️routers/../🧪️tests/🔬️opening-resolver/🦀️.rs:112:31
    |
112 |                 label: "norm".into(),
    |                               ^^^^ the trait `From<&str>` is not implemented for `LocalizedLabel`
    |
    = note: required for `&str` to implement `Into<LocalizedLabel>`
```
