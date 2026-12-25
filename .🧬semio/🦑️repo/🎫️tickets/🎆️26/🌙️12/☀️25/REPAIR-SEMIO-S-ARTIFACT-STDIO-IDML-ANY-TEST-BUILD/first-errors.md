# 🩹 First Errors of `semio-s-artifact-stdio-idml-any` (tests)

Workspace `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.toml`, revision `tree-20261225T0000`, checked on g1-m01 at 2026-12-25T07:14:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.toml --jobs 4 -p semio-s-artifact-stdio-idml-any -p semio-s-artifact-stdio-idml-story -p semio-s-artifact-stdio-idml -p semio-s-artifact-stdio-idml-tests -p semio-s-artifact-stdio-idml-schema`

## Error 1 (🏅️standards/🔖️8.0/🪆️subsets/✳️any/🧪️tests/🦀️.rs:27)

```text
error[E0599]: no associated function or constant named `KIND_ID` found for struct `DocumentWindowKit` in the current scope
  --> 🏅️standards/🔖️8.0/🪆️subsets/✳️any/🧪️tests/🦀️.rs:27:85
   |
27 |     assert!(editor.window_kinds.iter().any(|window| window.id == DocumentWindowKit::KIND_ID));
   |                                                                                     ^^^^^^^ associated function or constant not found in `DocumentWindowKit`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `WindowKit` which provides `KIND_ID` is implemented but not in scope; perhaps you want to import it
   |
 1 + use semio_plugin::WindowKit;
   |
```
