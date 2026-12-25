# 🩹 First Errors of `semio-s-artifact-writer-writer-inferences` (tests)

Workspace `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T13:43:13Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml --jobs 4 -p semio-s-artifact-writer-writer-v1 -p semio-s-artifact-writer-writer-typing-fold -p semio-s-artifact-writer-writer-editor -p semio-s-artifact-writer-writer-operations -p semio-s-artifact-writer-writer-tests-2 -p semio-s-artifact-writer-writer-inferences -p semio-s-artifact-writer-writer-schema -p semio-s-artifact-writer-writer-tests -p semio-s-artifact-writer-writer-rename-writer -p semio-s-artifact-writer-writer`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs:104)

```text
error[E0599]: no method named `decode` found for struct `BytesText<'_>` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs:104:89
    |
104 |             quick_xml::events::Event::Text(content) if inside => text.push_str(&content.decode().unwrap()),
    |                                                                                         ^^^^^^ method not found in `BytesText<'_>`
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs:106)

```text
error[E0599]: no method named `decode` found for struct `BytesRef<'_>` in the current scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs:106:35
    |
106 |                 let name = entity.decode().unwrap();
    |                                   ^^^^^^ method not found in `BytesRef<'_>`
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs:56)

```text
error: lifetime may not live long enough
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs:56:9
   |
55 |     let text = |node: &comrak::nodes::AstNode<'_>| {
   |                 ----  - let's call the lifetime of this reference `'1`
   |                 |
   |                 has type `&comrak::arena_tree::Node<'2, _>`
56 |         node.descendants()
   |         ^^^^^^^^^^^^^^^^^^ argument requires that `'1` must outlive `'2`
   |
   = note: requirement occurs because of the type `comrak::arena_tree::Node<'_, RefCell<Ast>>`, which makes the generic argument `'_` invariant
   = note: the struct `comrak::arena_tree::Node<'a, T>` is invariant over the parameter `'a`
   = help: see <https://doc.rust-lang.org/nomicon/subtyping.html> for more information about variance
```
