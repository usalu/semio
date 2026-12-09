# 🩹 First Errors of `semio-os-store-document` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:44:46Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-store-canonical-json -p semio-os-store-operation-wire -p semio-os-store-document -p semio-os-store-child -p semio-os-store-ephemeral -p semio-os-inference -p semio-os-directory -p semio-os-directory-client -p semio-os-directory-client-tests -p semio-os-directory-binary -p semio-os-directory-access-policy -p semio-os-directory-tests-1 -p semio-os-directory-tests-2 -p semio-os-directory-browser-actor -p semio-os-directory-check-in -p semio-os-directory-schema -p semio-os-playbook-contract -p semio-framework-artifact-playbook-playbook -p semio-os-spr-cli -p semio-os-command -p semio-os-command-tests -p semio-os-history-codec -p semio-os-history -p semio-os-history-identity`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📦️packages/🦀️rust/../../📜️history/💧️hydration/🚶️hydration-step/💧️change-hydration/🦀️.rs:158)

```text
error[E0599]: no associated function or constant named `as_ptr` found for struct `std::string::String` in the current scope
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📦️packages/🦀️rust/../../📜️history/💧️hydration/🚶️hydration-step/💧️change-hydration/🦀️.rs:158:154
     |
 158 | ...ption.as_ref().map(String::as_ptr);
     |                               ^^^^^^ associated function or constant not found in `std::string::String`
     |
help: there is a method `as_str` with a similar name
    --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/alloc/src/string.rs:1055:5
     |
1055 |     pub const fn as_str(&self) -> &str {
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: the function `as_ptr` is implemented on `str`
     |
 158 -    let id=source.id.as_ptr();let ids=source.edit_ids.as_ptr();let saved=source.saved_at.as_ptr();let description=source.description.as_ref().map(String::as_ptr);
 158 +    let id=source.id.as_ptr();let ids=source.edit_ids.as_ptr();let saved=source.saved_at.as_ptr();let description=source.description.as_ref().map(str::as_ptr);
     |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📦️packages/🦀️rust/../../📜️history/💧️hydration/🚶️hydration-step/💧️change-hydration/🦀️.rs:160)

```text
error[E0599]: no associated function or constant named `as_ptr` found for struct `std::string::String` in the current scope
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📦️packages/🦀️rust/../../📜️history/💧️hydration/🚶️hydration-step/💧️change-hydration/🦀️.rs:160:169
     |
 160 | ...ption.as_ref().map(String::as_ptr),description);
     |                               ^^^^^^ associated function or constant not found in `std::string::String`
     |
help: there is a method `as_str` with a similar name
    --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/alloc/src/string.rs:1055:5
     |
1055 |     pub const fn as_str(&self) -> &str {
     |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: the function `as_ptr` is implemented on `str`
     |
 160 -    assert_eq!(value.id.as_ptr(),id);assert_eq!(value.edit_ids.as_ptr(),ids);assert_eq!(value.saved_at.as_ptr(),saved);assert_eq!(value.description.as_ref().map(String::as_ptr),description);
 160 +    assert_eq!(value.id.as_ptr(),id);assert_eq!(value.edit_ids.as_ptr(),ids);assert_eq!(value.saved_at.as_ptr(),saved);assert_eq!(value.description.as_ref().map(str::as_ptr),description);
     |
```
