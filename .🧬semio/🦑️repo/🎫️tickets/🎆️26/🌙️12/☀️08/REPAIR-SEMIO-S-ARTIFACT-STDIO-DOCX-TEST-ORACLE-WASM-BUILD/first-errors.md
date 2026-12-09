# 🩹 First Errors of `semio-s-artifact-stdio-docx-test-oracle` (wasm)

Workspace `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🔮️oracles/📦️packages/🦀️rust/Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T13:44:11Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🔮️oracles/📦️packages/🦀️rust/Cargo.toml --jobs 1 -p semio-s-artifact-stdio-docx-test-oracle`

## Error 1 (../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:11)

```text
error: type `DPath` is private
  --> ../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:11:24
   |
11 |             let path = json_to_path(&params.get("path").cloned().unwrap_or(Json::Null));
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 2 (../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:13)

```text
error: type `DPathSegment` is private
  --> ../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:13:24
   |
13 |             let list = resolve_blocks_mut(&mut pkg.body, &path.segments).ok_or("insert-block: path does not resolve to a block list")?;
   |                        ^^^^^^^^^^^^^^^^^^ private type
```

## Error 3 (../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:13)

```text
error: type `DPathSegment` is private
  --> ../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:13:58
   |
13 |             let list = resolve_blocks_mut(&mut pkg.body, &path.segments).ok_or("insert-block: path does not resolve to a block list")?;
   |                                                          ^^^^^^^^^^^^^^ private type
```

## Error 4 (../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:14)

```text
error: type `DPath` is private
  --> ../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:14:25
   |
14 |             let index = path.index.min(list.len());
   |                         ^^^^ private type
```

## Error 5 (../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:18)

```text
error: type `DPath` is private
  --> ../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:18:24
   |
18 |             let path = json_to_path(&params.get("path").cloned().unwrap_or(Json::Null));
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 6 (../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:19)

```text
error: type `DPathSegment` is private
  --> ../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:19:24
   |
19 |             let list = resolve_blocks_mut(&mut pkg.body, &path.segments).ok_or("remove-block: path does not resolve to a block list")?;
   |                        ^^^^^^^^^^^^^^^^^^ private type
```

## Error 7 (../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:19)

```text
error: type `DPathSegment` is private
  --> ../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:19:58
   |
19 |             let list = resolve_blocks_mut(&mut pkg.body, &path.segments).ok_or("remove-block: path does not resolve to a block list")?;
   |                                                          ^^^^^^^^^^^^^^ private type
```

## Error 8 (../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:20)

```text
error: type `DPath` is private
  --> ../../././././../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🔮️oracles/./🔁️forward-inverse-and-routing/🦀️.rs:20:16
   |
20 |             if path.index >= list.len() {
   |                ^^^^ private type
```
