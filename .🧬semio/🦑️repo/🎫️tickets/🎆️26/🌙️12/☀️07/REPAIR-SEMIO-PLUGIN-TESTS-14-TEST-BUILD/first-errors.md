# 🩹 First Errors of `semio-plugin-tests-14` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:14:57Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-instance-typed-ops -p semio-plugin-instance-children -p semio-plugin-instance-members -p semio-plugin-retained-command -p semio-plugin-retained-command-operation -p semio-plugin-retained-work -p semio-plugin-retained-command-tests -p semio-plugin-tests-17 -p semio-plugin-tests-19 -p semio-plugin-tests-07 -p semio-plugin-tests-10 -p semio-plugin-tests-06 -p semio-plugin-tests-03 -p semio-plugin-tests-04 -p semio-plugin-tests-05 -p semio-plugin-tests-14 -p semio-plugin-tests-01 -p semio-plugin-tests-02 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:132)

```text
error[E0433]: cannot find type `Component` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:132:17
    |
132 |             let Component::Surface(props) = node.component else { panic!("expected Surface") };
    |                 ^^^^^^^^^ use of undeclared type `Component`
    |
help: consider importing one of these enums
    |
 28 +     use crate::store::Component;
    |
 28 +     use std::path::Component;
    |
 28 +     use semio_os_kernel::Component;
    |
 28 +     use semio_plugin_instance_app::Component;
    |
    = and 1 other candidate
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:135)

```text
error[E0425]: cannot find function `built_carrier_text` in module `artifact_app_laws`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:135:115
    |
135 | ...rier.key.as_str(), artifact_app_laws::built_carrier_text(carrier)));
    |                                          ^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:152)

```text
error[E0433]: cannot find type `Component` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:152:13
    |
152 |         let Component::Surface(props) = node.component else { panic!("expected Surface") };
    |             ^^^^^^^^^ use of undeclared type `Component`
    |
help: consider importing one of these enums
    |
 28 +     use crate::store::Component;
    |
 28 +     use std::path::Component;
    |
 28 +     use semio_os_kernel::Component;
    |
 28 +     use semio_plugin_instance_app::Component;
    |
    = and 1 other candidate
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:155)

```text
error[E0425]: cannot find function `built_carrier_text` in module `artifact_app_laws`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:155:111
    |
155 | ...rier.key.as_str(), artifact_app_laws::built_carrier_text(carrier)));
    |                                          ^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:166)

```text
error[E0433]: cannot find type `Component` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:166:13
    |
166 |         let Component::Surface(props) = node.component else { panic!("expected Surface") };
    |             ^^^^^^^^^ use of undeclared type `Component`
    |
help: consider importing one of these enums
    |
 28 +     use crate::store::Component;
    |
 28 +     use std::path::Component;
    |
 28 +     use semio_os_kernel::Component;
    |
 28 +     use semio_plugin_instance_app::Component;
    |
    = and 1 other candidate
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:187)

```text
error[E0433]: cannot find type `SurfaceKind` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:187:50
    |
187 |         assert_eq!(props, semio_ui_scene::encode(SurfaceKind::TextEditor, &spine).expect("bounded fixture"));
    |                                                  ^^^^^^^^^^^ use of undeclared type `SurfaceKind`
    |
help: consider importing one of these enums
    |
 28 +     use semio_plugin_instance_app::SurfaceKind;
    |
 28 +     use semio_ui_contract::SurfaceKind;
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:194)

```text
error[E0433]: cannot find type `Component` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:194:13
    |
194 |         let Component::Surface(props) = &node.component else { panic!("expected Surface") };
    |             ^^^^^^^^^ use of undeclared type `Component`
    |
help: consider importing one of these enums
    |
 28 +     use crate::store::Component;
    |
 28 +     use std::path::Component;
    |
 28 +     use semio_os_kernel::Component;
    |
 28 +     use semio_plugin_instance_app::Component;
    |
    = and 1 other candidate
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:197)

```text
error[E0425]: cannot find function `built_carrier_text` in module `artifact_app_laws`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍍️tests-14/../../🧪️tests/🔬️app-window-kits/🦀️.rs:197:111
    |
197 | ...rier.key.as_str(), artifact_app_laws::built_carrier_text(carrier)));
    |                                          ^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```
