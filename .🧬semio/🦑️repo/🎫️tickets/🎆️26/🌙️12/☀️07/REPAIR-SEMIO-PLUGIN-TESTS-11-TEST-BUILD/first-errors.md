# 🩹 First Errors of `semio-plugin-tests-11` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:15:01Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-instance-typed-ops -p semio-plugin-instance-children -p semio-plugin-instance-members -p semio-plugin-retained-command -p semio-plugin-retained-command-operation -p semio-plugin-retained-work -p semio-plugin-retained-command-tests -p semio-plugin-tests-17 -p semio-plugin-tests-19 -p semio-plugin-tests-07 -p semio-plugin-tests-10 -p semio-plugin-tests-06 -p semio-plugin-tests-03 -p semio-plugin-tests-04 -p semio-plugin-tests-05 -p semio-plugin-tests-14 -p semio-plugin-tests-01 -p semio-plugin-tests-02 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🪪️codec-binding/../../../../🧪️tests/🪪️codec-binding/🦀️.rs:12)

```text
error[E0433]: cannot find module or crate `declarations` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🪪️codec-binding/../../../../🧪️tests/🪪️codec-binding/🦀️.rs:12:97
   |
12 | ... TestConfigMutation>(schema, declarations::fixture::STD1_ANY_DIALECT)],
   |                                 ^^^^^^^^^^^^ use of unresolved module or unlinked crate `declarations`
   |
   = help: if you wanted to use a crate named `declarations`, use `cargo add declarations` to add it to your `Cargo.toml`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🪪️codec-binding/../../../../🧪️tests/🪪️codec-binding/🦀️.rs:48)

```text
error[E0433]: cannot find module or crate `declarations` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🪪️codec-binding/../../../../🧪️tests/🪪️codec-binding/🦀️.rs:48:23
   |
48 |     let declaration = declarations::fixture::build_declaration();
   |                       ^^^^^^^^^^^^ use of unresolved module or unlinked crate `declarations`
   |
   = help: if you wanted to use a crate named `declarations`, use `cargo add declarations` to add it to your `Cargo.toml`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🪪️codec-binding/../../../../🧪️tests/🪪️codec-binding/🦀️.rs:81)

```text
error[E0433]: cannot find module or crate `declarations` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🪪️codec-binding/../../../../🧪️tests/🪪️codec-binding/🦀️.rs:81:26
   |
81 |     type App = EditorApp<declarations::fixture::Std1AnyEditor>;
   |                          ^^^^^^^^^^^^ use of unresolved module or unlinked crate `declarations`
   |
   = help: if you wanted to use a crate named `declarations`, use `cargo add declarations` to add it to your `Cargo.toml`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🪪️codec-binding/../../../../🧪️tests/🪪️codec-binding/🦀️.rs:82)

```text
error[E0433]: cannot find module or crate `declarations` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🪪️codec-binding/../../../../🧪️tests/🪪️codec-binding/🦀️.rs:82:16
   |
82 |     let tree = declarations::fixture::build_declaration();
   |                ^^^^^^^^^^^^ use of unresolved module or unlinked crate `declarations`
   |
   = help: if you wanted to use a crate named `declarations`, use `cargo add declarations` to add it to your `Cargo.toml`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🪪️codec-binding/../../../../🧪️tests/🪪️codec-binding/🦀️.rs:49)

```text
error[E0433]: cannot find module or crate `declarations` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🪪️codec-binding/../../../../🧪️tests/🪪️codec-binding/🦀️.rs:49:16
   |
49 |     let rows = declarations::artifact_declaration_bindings("testkit", std::slice::from_ref(&declaration));
   |                ^^^^^^^^^^^^ use of unresolved module or unlinked crate `declarations`
   |
   = help: if you wanted to use a crate named `declarations`, use `cargo add declarations` to add it to your `Cargo.toml`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⏲️reactor-tasks/🧱️unit-1/../../../../../⚛️reactor/🧪️tests/🔬️job-render-binding/🦀️.rs:49)

```text
error[E0425]: cannot find value `REACTOR_TASK_SLOTS` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⏲️reactor-tasks/🧱️unit-1/../../../../../⚛️reactor/🧪️tests/🔬️job-render-binding/🦀️.rs:49:31
   |
49 |     assert!(registry.bind(3 + REACTOR_TASK_SLOTS as u32, 10).is_err());
   |                               ^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⏲️reactor-tasks/🧱️unit-1/../../../../../⚛️reactor/🧪️tests/🔬️job-render-binding/🦀️.rs:50)

```text
error[E0425]: cannot find value `REACTOR_TASK_SLOTS` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⏲️reactor-tasks/🧱️unit-1/../../../../../⚛️reactor/🧪️tests/🔬️job-render-binding/🦀️.rs:50:34
   |
50 |     assert!(registry.bind(4, 9 + REACTOR_TASK_SLOTS as u64).is_err());
   |                                  ^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⏲️reactor-tasks/🧱️unit-1/../../../../../⚛️reactor/🧪️tests/🔬️job-render-binding/🦀️.rs:52)

```text
error[E0425]: cannot find value `REACTOR_TASK_SLOTS` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⏲️reactor-tasks/🧱️unit-1/../../../../../⚛️reactor/🧪️tests/🔬️job-render-binding/🦀️.rs:52:34
   |
52 |     assert!(registry.bind(4, 9 + REACTOR_TASK_SLOTS as u64).is_err());
   |                                  ^^^^^^^^^^^^^^^^^^ not found in this scope
```
