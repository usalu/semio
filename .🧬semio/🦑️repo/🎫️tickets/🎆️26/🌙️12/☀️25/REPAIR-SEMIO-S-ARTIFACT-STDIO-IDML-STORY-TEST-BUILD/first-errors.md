# 🩹 First Errors of `semio-s-artifact-stdio-idml-story` (tests)

Workspace `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.toml`, revision `tree-20261225T0000`, checked on g1-m01 at 2026-12-25T07:14:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.toml --jobs 4 -p semio-s-artifact-stdio-idml-any -p semio-s-artifact-stdio-idml-story -p semio-s-artifact-stdio-idml -p semio-s-artifact-stdio-idml-tests -p semio-s-artifact-stdio-idml-schema`

## Error 1 (📖️story/🧪️tests/🦀️.rs:27)

```text
error[E0277]: can't compare `str` with `[u8; 7]`
  --> 📖️story/🧪️tests/🦀️.rs:27:58
   |
27 |             Event::Start(start) if start.name().as_ref() == b"Content" => {
   |                                                          ^^ no implementation for `str == [u8; 7]`
   |
   = help: the trait `PartialEq<[u8; 7]>` is not implemented for `str`
   = help: the following other types implement trait `PartialEq<Rhs>`:
             `&str` implements `PartialEq<ByteStr>`
             `&str` implements `PartialEq<ByteString>`
             `&str` implements `PartialEq<Cow<'_, str>>`
             `&str` implements `PartialEq<OsString>`
             `&str` implements `PartialEq<Value>`
             `&str` implements `PartialEq<semio_framework_pack_json_core::object_and_value::Value>`
             `&str` implements `PartialEq<std::string::String>`
             `str` implements `PartialEq<ByteStr>`
           and 10 others
   = note: required for `&str` to implement `PartialEq<&[u8; 7]>`
```

## Error 2 (📖️story/🧪️tests/🦀️.rs:31)

```text
error[E0277]: can't compare `str` with `[u8; 7]`
  --> 📖️story/🧪️tests/🦀️.rs:31:58
   |
31 |             Event::Empty(start) if start.name().as_ref() == b"Content" => runs.push(String::new()),
   |                                                          ^^ no implementation for `str == [u8; 7]`
   |
   = help: the trait `PartialEq<[u8; 7]>` is not implemented for `str`
   = help: the following other types implement trait `PartialEq<Rhs>`:
             `&str` implements `PartialEq<ByteStr>`
             `&str` implements `PartialEq<ByteString>`
             `&str` implements `PartialEq<Cow<'_, str>>`
             `&str` implements `PartialEq<OsString>`
             `&str` implements `PartialEq<Value>`
             `&str` implements `PartialEq<semio_framework_pack_json_core::object_and_value::Value>`
             `&str` implements `PartialEq<std::string::String>`
             `str` implements `PartialEq<ByteStr>`
           and 10 others
   = note: required for `&str` to implement `PartialEq<&[u8; 7]>`
```

## Error 3 (📖️story/🧪️tests/🦀️.rs:32)

```text
error[E0599]: no method named `decode` found for struct `BytesText<'_>` in the current scope
  --> 📖️story/🧪️tests/🦀️.rs:32:82
   |
32 |             Event::Text(text) if open => runs.last_mut().unwrap().push_str(&text.decode().unwrap()),
   |                                                                                  ^^^^^^ method not found in `BytesText<'_>`
```

## Error 4 (📖️story/🧪️tests/🦀️.rs:34)

```text
error[E0599]: no method named `decode` found for struct `BytesRef<'_>` in the current scope
  --> 📖️story/🧪️tests/🦀️.rs:34:38
   |
34 |                 let name = reference.decode().unwrap();
   |                                      ^^^^^^ method not found in `BytesRef<'_>`
```

## Error 5 (📖️story/🧪️tests/🦀️.rs:38)

```text
error[E0277]: can't compare `str` with `[u8; 7]`
  --> 📖️story/🧪️tests/🦀️.rs:38:52
   |
38 |             Event::End(end) if end.name().as_ref() == b"Content" => open = false,
   |                                                    ^^ no implementation for `str == [u8; 7]`
   |
   = help: the trait `PartialEq<[u8; 7]>` is not implemented for `str`
   = help: the following other types implement trait `PartialEq<Rhs>`:
             `&str` implements `PartialEq<ByteStr>`
             `&str` implements `PartialEq<ByteString>`
             `&str` implements `PartialEq<Cow<'_, str>>`
             `&str` implements `PartialEq<OsString>`
             `&str` implements `PartialEq<Value>`
             `&str` implements `PartialEq<semio_framework_pack_json_core::object_and_value::Value>`
             `&str` implements `PartialEq<std::string::String>`
             `str` implements `PartialEq<ByteStr>`
           and 10 others
   = note: required for `&str` to implement `PartialEq<&[u8; 7]>`
```
