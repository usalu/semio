# 🩹 First Errors of `semio-os-flow-host-session` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m14 at 2026-12-22T09:54:24Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-invocation -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring -p semio-os-flow-host-read -p semio-os-flow-host-receiving -p semio-os-flow-host -p semio-os-flow-host-preview-status -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:210)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:210:20
    |
210 |         let cases: serde_json::Value = serde_json::from_str(include_str!("status-cases.json")).unwrap();
    |                    ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
    |
206 +     use protocol::serde_json;
    |
206 +     use semio_framework_value::serde_json;
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:210)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:210:40
    |
210 |         let cases: serde_json::Value = serde_json::from_str(include_str!("status-cases.json")).unwrap();
    |                                        ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
    |
206 +     use protocol::serde_json;
    |
206 +     use semio_framework_value::serde_json;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:218)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:218:25
    |
218 | ...   let actual: serde_json::Value = serde_json::from_str(&project_flow_status_json(&snapshot, &remaining, &case["evaluation"].to_...
    |                   ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
    |
206 +     use protocol::serde_json;
    |
206 +     use semio_framework_value::serde_json;
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:218)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:218:45
    |
218 | ...   let actual: serde_json::Value = serde_json::from_str(&project_flow_status_json(&snapshot, &remaining, &case["evaluation"].to_...
    |                                       ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
    |
206 +     use protocol::serde_json;
    |
206 +     use semio_framework_value::serde_json;
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs:448)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs:448:17
    |
448 |         session.repaint(&host, false, false);
    |                 ^^^^^^^--------------------- argument #4 of type `std::option::Option<&str>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs:241:8
    |
241 |     fn repaint(&mut self, host: &FlowHost, converged: bool, keep_convergence: bool, previous_fallback: Option<&str>) -> bool {
    |        ^^^^^^^                                                                      -------------------------------
help: provide the argument
    |
448 |         session.repaint(&host, false, false, /* std::option::Option<&str> */);
    |                                            +++++++++++++++++++++++++++++++++
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs:450)

```text
error[E0061]: this method takes 4 arguments but 3 arguments were supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs:450:17
    |
450 |         session.repaint(&host, true, false);
    |                 ^^^^^^^-------------------- argument #4 of type `std::option::Option<&str>` is missing
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs:241:8
    |
241 |     fn repaint(&mut self, host: &FlowHost, converged: bool, keep_convergence: bool, previous_fallback: Option<&str>) -> bool {
    |        ^^^^^^^                                                                      -------------------------------
help: provide the argument
    |
450 |         session.repaint(&host, true, false, /* std::option::Option<&str> */);
    |                                           +++++++++++++++++++++++++++++++++
```
