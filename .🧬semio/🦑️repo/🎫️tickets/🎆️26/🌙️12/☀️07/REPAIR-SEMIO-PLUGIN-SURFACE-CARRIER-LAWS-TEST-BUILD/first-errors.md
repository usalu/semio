# 🩹 First Errors of `semio-plugin-surface-carrier-laws` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:06:37Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-child-group-publication-laws -p semio-plugin-testing-acceptance -p semio-plugin-surface-carrier-laws -p semio-plugin-surface-fixture -p semio-plugin-guest-contract -p semio-plugin-instance-original-typing -p semio-plugin-instance-initialization -p semio-plugin-native-identity-tests -p semio-plugin-instance-natural-publication -p semio-plugin-instance-close-maintenance -p semio-plugin-instance-stores -p semio-plugin-instance-reserved -p semio-plugin-instance-jobs -p semio-plugin-declared-capture-tests -p semio-plugin-instance-docs -p semio-plugin-instance-docs-envelope -p semio-plugin-instance-history -p semio-plugin-instance-app -p semio-plugin-instance-dispatch -p semio-plugin-instance-render -p semio-plugin-instance-surface -p semio-plugin-instance-extension -p semio-plugin-instance-construction -p semio-plugin-instance-commands`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:20)

```text
error[E0425]: cannot find function `project_and_retire_fixture_tree` in module `artifact_app_laws`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:20:73
   |
20 |         let projected: Value = serde_json::from_str(&artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap()).unwrap();
   |                                                                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:46)

```text
error[E0425]: cannot find function `fixture_carrier_text` in module `artifact_app_laws`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:46:39
   |
46 |         assert_eq!(artifact_app_laws::fixture_carrier_text(&projected), payload);
   |                                       ^^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:69)

```text
error[E0425]: cannot find function `project_and_retire_fixture_tree` in module `artifact_app_laws`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:69:73
   |
69 | ...n::from_str(&artifact_app_laws::project_and_retire_fixture_tree(section_component_tree(section, payload).unwrap()).unwrap()).unwr...
   |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:79)

```text
error[E0425]: cannot find function `fixture_carrier_text` in module `artifact_app_laws`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:79:39
   |
79 |         assert_eq!(artifact_app_laws::fixture_carrier_text(&projected), payload);
   |                                       ^^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:94)

```text
error[E0425]: cannot find function `project_and_retire_fixture_tree` in module `artifact_app_laws`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:94:74
   |
94 | ...n::from_str(&artifact_app_laws::project_and_retire_fixture_tree(crate::window_surface::built_to_component_tree(node)).unwrap()).u...
   |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:120)

```text
error[E0425]: cannot find function `fixture_carrier_text` in module `artifact_app_laws`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:120:39
    |
120 |         assert_eq!(artifact_app_laws::fixture_carrier_text(carrier), payload);
    |                                       ^^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:167)

```text
error[E0425]: cannot find function `decode_fixture_scene_with_lanes` in module `artifact_app_laws`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:167:80
    |
167 | ...rld3dScene = artifact_app_laws::decode_fixture_scene_with_lanes(&serde_json::to_string(&projection).unwrap()).unwrap();
    |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:205)

```text
error[E0425]: cannot find function `decode_fixture_scene_with_lanes` in module `artifact_app_laws`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🪟️surface-carriers/🦀️.rs:205:39
    |
205 | ...   assert_eq!(artifact_app_laws::decode_fixture_scene_with_lanes::<semio_ui_scene::IconRenderScene>(&serde_json::to_string(&proj...
    |                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```
