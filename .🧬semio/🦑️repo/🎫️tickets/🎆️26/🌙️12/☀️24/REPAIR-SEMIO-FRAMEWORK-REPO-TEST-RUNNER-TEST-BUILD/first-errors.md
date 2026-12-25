# 🩹 First Errors of `semio-framework-repo-test-runner` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-m17 at 2026-12-24T09:17:30Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-framework-repo-dashboard -p semio-framework-repo-dashboard-terminal-keys -p semio-framework-repo-dashboard-keymap-editor -p semio-framework-repo-dashboard-labels -p semio-framework-repo-dashboard-language-choice -p semio-framework-repo-dashboard-terminal-fleet-view -p semio-framework-repo-dashboard-feedback -p semio-framework-repo-dashboard-terminal -p semio-framework-repo-dashboard-plane-read -p semio-framework-repo-dashboard-launcher -p semio-framework-repo-dashboard-terminal-laws -p semio-framework-repo-dashboard-terminal-core -p semio-framework-repo-dashboard-cli -p semio-framework-repo-dashboard-core -p semio-framework-repo-dashboard-launch -p semio-framework-repo-tickets -p semio-framework-repo-tickets-core -p semio-framework-repo-goals -p semio-framework-repo-test-runner -p semio-framework-repo-workspace -p semio-framework-repo-installation -p semio-framework-repo-metrics -p semio-framework-repo-model -p semio-framework-repo-model-entity`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:142)

```text
error[E0433]: cannot find module or crate `listing` in this scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:142:28
    |
142 |         let mut evidence = listing::Evidence::new(&workspace);
    |                            ^^^^^^^ function `listing` is not a crate or module
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:18)

```text
error[E0425]: cannot find function `described_workspace` in this scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:18:20
   |
18 |         let held = described_workspace(&bytes);
   |                    ^^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:20)

```text
error[E0277]: the size for values of type `[test_rust::Package]` cannot be known at compilation time
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:20:16
   |
20 |         if let Some((_, rows)) = held { assert_eq!(projection(&rows), fixture["packages"]); }
   |                ^^^^^^^^^^^^^^^ doesn't have a size known at compile-time
   |
   = help: within `(_, [test_rust::Package])`, the trait `Sized` is not implemented for `[test_rust::Package]`
   = note: required because it appears within the type `(_, [test_rust::Package])`
note: required by a bound in `Some`
  --> /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/core/src/option.rs:606:4
```

## Error 4 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:135)

```text
error[E0560]: struct `test_rust::Package` has no field named `id`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:135:13
    |
135 |             id: package["package"].as_str().unwrap().to_owned(),
    |             ^^ `test_rust::Package` does not have this field
    |
    = note: all struct fields are already assigned
```

## Error 5 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:145)

```text
error[E0425]: cannot find function `harness_executable` in this scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:145:30
    |
145 |             let executable = harness_executable(header).unwrap();
    |                              ^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 6 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:150)

```text
error[E0609]: no field `id` on type `&test_rust::Package`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:150:82
    |
150 | ...   let frame = json!({"reason":"compiler-artifact","package_id":package.id,"executable":executable,"target":{"name":target,"kind...
    |                                                                            ^^ unknown field
    |
    = note: available fields are: `name`, `lib`, `tests`, `directory`
```

## Error 7 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:191)

```text
error[E0560]: struct `test_rust::Package` has no field named `id`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🏃️test-runner/📦️packages/🦀️rust/../../../📚️library/🏗️build/🦀️test-rust/🧪️tests/🦀️.rs:191:36
    |
191 |     let workspace = vec![Package { id: "semio-kernel".into(), name: "semio-kernel".into(), lib: "semio_kernel".into(), tests: vec![...
    |                                    ^^ `test_rust::Package` does not have this field
    |
    = note: all struct fields are already assigned
```
