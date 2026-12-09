# 🩹 First Errors of `semio-framework-repo-cargo-generated-sources` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m04 at 2026-12-08T13:51:09Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-framework-repo-commit-core -p semio-framework-repo-command-setup -p semio-framework-repo-command-stdio -p semio-framework-repo-command-release -p semio-framework-repo-command-cpp -p semio-framework-repo-command-os -p semio-framework-repo-command-schema -p semio-framework-repo-schema-twins -p semio-framework-repo-schema-parsers -p semio-framework-repo-schema-json-text -p semio-framework-repo-schema-parsers-unowned -p semio-framework-repo-command-context -p semio-framework-repo-command-scale-fixture -p semio-framework-repo-command-code-style -p semio-framework-repo-cargo-ledger -p semio-framework-repo-cargo-growth -p semio-framework-repo-cargo-seeded-lane -p semio-framework-repo-cargo-test-policy -p semio-framework-repo-cargo-jobserver -p semio-framework-repo-cargo-generated-sources -p semio-framework-repo-cargo-base -p semio-framework-repo-cargo-capture -p semio-framework-repo-cargo-lock -p semio-framework-repo-cargo-image-shards`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:119)

```text
error[E0061]: this function takes 10 arguments but 9 arguments were supplied
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:119:15
    |
119 | ... = prepare(&base, &manifest, &[("A".to_owned(), "1".to_owned())], Some(runtime), None, &Scope::Workspace, None, &record, &|| false).un...
    |       ^^^^^^^------------------------------------------------------------------------------------------------------------------------- argument #10 of type `&dyn for<'a> Fn(&'a Failure)` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🦀️.rs:340:8
    |
340 | ...fn prepare(workspace_root: &Path, manifest: &Path, environment: &[(String, String)], runtime: Option<&Path>, contracts: Option<&[(String, Contract)]>, scope: &Scope, records: Option<&Path>, runner: &dyn Runner, cancelled: &dyn Fn() -> bool, explain: &dyn Fn(&Failure)) -...
    |       ^^^^^^^                                                                                                                                                                                                                                       --------------------------
help: provide the argument
    |
119 |     let ran = prepare(&base, &manifest, &[("A".to_owned(), "1".to_owned())], Some(runtime), None, &Scope::Workspace, None, &record, &|| false, /* &dyn for<'a> Fn(&'a Failure) */).unwrap();
    |                                                                                                                                              ++++++++++++++++++++++++++++++++++++
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:135)

```text
error[E0061]: this function takes 10 arguments but 9 arguments were supplied
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:135:22
    |
135 | ... = prepare(&base, &manifest, &[("SEMIO_TASK_PROJECT".to_owned(), "x".to_owned())], None, None, &Scope::Workspace, None, &record, &|| false).un...
    |       ^^^^^^^--------------------------------------------------------------------------------------------------------------------------------- argument #10 of type `&dyn for<'a> Fn(&'a Failure)` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🦀️.rs:340:8
    |
340 | ...fn prepare(workspace_root: &Path, manifest: &Path, environment: &[(String, String)], runtime: Option<&Path>, contracts: Option<&[(String, Contract)]>, scope: &Scope, records: Option<&Path>, runner: &dyn Runner, cancelled: &dyn Fn() -> bool, explain: &dyn Fn(&Failure)) -...
    |       ^^^^^^^                                                                                                                                                                                                                                       --------------------------
help: provide the argument
    |
135 |     let under_task = prepare(&base, &manifest, &[("SEMIO_TASK_PROJECT".to_owned(), "x".to_owned())], None, None, &Scope::Workspace, None, &record, &|| false, /* &dyn for<'a> Fn(&'a Failure) */).unwrap();
    |                                                                                                                                                             ++++++++++++++++++++++++++++++++++++
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:137)

```text
error[E0061]: this function takes 10 arguments but 9 arguments were supplied
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:137:19
    |
137 |     let without = prepare(&base, &manifest, &[], None, None, &Scope::Workspace, None, &record, &|| false).unwrap_err();
    |                   ^^^^^^^-------------------------------------------------------------------------------- argument #10 of type `&dyn for<'a> Fn(&'a Failure)` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🦀️.rs:340:8
    |
340 | ...fn prepare(workspace_root: &Path, manifest: &Path, environment: &[(String, String)], runtime: Option<&Path>, contracts: Option<&[(String, Contract)]>, scope: &Scope, records: Option<&Path>, runner: &dyn Runner, cancelled: &dyn Fn() -> bool, explain: &dyn Fn(&Failure)) -...
    |       ^^^^^^^                                                                                                                                                                                                                                       --------------------------
help: provide the argument
    |
137 |     let without = prepare(&base, &manifest, &[], None, None, &Scope::Workspace, None, &record, &|| false, /* &dyn for<'a> Fn(&'a Failure) */).unwrap_err();
    |                                                                                                         ++++++++++++++++++++++++++++++++++++
```

## Error 4 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:139)

```text
error[E0061]: this function takes 10 arguments but 9 arguments were supplied
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:139:13
    |
139 |     assert!(prepare(&base, &manifest, &[], Some(runtime), None, &Scope::Workspace, None, &record, &|| true).is_err());
    |             ^^^^^^^---------------------------------------------------------------------------------------- argument #10 of type `&dyn for<'a> Fn(&'a Failure)` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🦀️.rs:340:8
    |
340 | ...fn prepare(workspace_root: &Path, manifest: &Path, environment: &[(String, String)], runtime: Option<&Path>, contracts: Option<&[(String, Contract)]>, scope: &Scope, records: Option<&Path>, runner: &dyn Runner, cancelled: &dyn Fn() -> bool, explain: &dyn Fn(&Failure)) -...
    |       ^^^^^^^                                                                                                                                                                                                                                       --------------------------
help: provide the argument
    |
139 |     assert!(prepare(&base, &manifest, &[], Some(runtime), None, &Scope::Workspace, None, &record, &|| true, /* &dyn for<'a> Fn(&'a Failure) */).is_err());
    |                                                                                                           ++++++++++++++++++++++++++++++++++++
```

## Error 5 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:158)

```text
error[E0061]: this function takes 10 arguments but 9 arguments were supplied
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:158:15
    |
158 | ... = prepare(&base, &manifest, &[("PATH".to_owned(), std::env::var("PATH").unwrap_or_default())], Some(&node), None, &Scope::Workspace, None, &runner, &|| false).un...
    |       ^^^^^^^----------------------------------------------------------------------------------------------------------------------------------------------------- argument #10 of type `&dyn for<'a> Fn(&'a Failure)` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🦀️.rs:340:8
    |
340 | ...fn prepare(workspace_root: &Path, manifest: &Path, environment: &[(String, String)], runtime: Option<&Path>, contracts: Option<&[(String, Contract)]>, scope: &Scope, records: Option<&Path>, runner: &dyn Runner, cancelled: &dyn Fn() -> bool, explain: &dyn Fn(&Failure)) -...
    |       ^^^^^^^                                                                                                                                                                                                                                       --------------------------
help: provide the argument
    |
158 |     let ran = prepare(&base, &manifest, &[("PATH".to_owned(), std::env::var("PATH").unwrap_or_default())], Some(&node), None, &Scope::Workspace, None, &runner, &|| false, /* &dyn for<'a> Fn(&'a Failure) */).unwrap();
    |                                                                                                                                                                          ++++++++++++++++++++++++++++++++++++
```

## Error 6 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:168)

```text
error[E0061]: this function takes 10 arguments but 9 arguments were supplied
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:168:19
    |
168 | ... = prepare(&base, &manifest, &[("PATH".to_owned(), std::env::var("PATH").unwrap_or_default())], Some(&node), None, &Scope::Workspace, None, &runner, &|| false).un...
    |       ^^^^^^^----------------------------------------------------------------------------------------------------------------------------------------------------- argument #10 of type `&dyn for<'a> Fn(&'a Failure)` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🦀️.rs:340:8
    |
340 | ...fn prepare(workspace_root: &Path, manifest: &Path, environment: &[(String, String)], runtime: Option<&Path>, contracts: Option<&[(String, Contract)]>, scope: &Scope, records: Option<&Path>, runner: &dyn Runner, cancelled: &dyn Fn() -> bool, explain: &dyn Fn(&Failure)) -...
    |       ^^^^^^^                                                                                                                                                                                                                                       --------------------------
help: provide the argument
    |
168 |     let failure = prepare(&base, &manifest, &[("PATH".to_owned(), std::env::var("PATH").unwrap_or_default())], Some(&node), None, &Scope::Workspace, None, &runner, &|| false, /* &dyn for<'a> Fn(&'a Failure) */).unwrap_err();
    |                                                                                                                                                                              ++++++++++++++++++++++++++++++++++++
```

## Error 7 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:171)

```text
error[E0061]: this function takes 10 arguments but 9 arguments were supplied
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:171:18
    |
171 | ... = prepare(&base, &manifest, &[("PATH".to_owned(), std::env::var("PATH").unwrap_or_default())], Some(&node), None, &Scope::Workspace, None, &runner, &|| false).un...
    |       ^^^^^^^----------------------------------------------------------------------------------------------------------------------------------------------------- argument #10 of type `&dyn for<'a> Fn(&'a Failure)` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🦀️.rs:340:8
    |
340 | ...fn prepare(workspace_root: &Path, manifest: &Path, environment: &[(String, String)], runtime: Option<&Path>, contracts: Option<&[(String, Contract)]>, scope: &Scope, records: Option<&Path>, runner: &dyn Runner, cancelled: &dyn Fn() -> bool, explain: &dyn Fn(&Failure)) -...
    |       ^^^^^^^                                                                                                                                                                                                                                       --------------------------
help: provide the argument
    |
171 |     let silent = prepare(&base, &manifest, &[("PATH".to_owned(), std::env::var("PATH").unwrap_or_default())], Some(&node), None, &Scope::Workspace, None, &runner, &|| false, /* &dyn for<'a> Fn(&'a Failure) */).unwrap_err();
    |                                                                                                                                                                             ++++++++++++++++++++++++++++++++++++
```

## Error 8 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:185)

```text
error[E0061]: this function takes 10 arguments but 9 arguments were supplied
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:185:23
    |
185 | ...re = prepare(&base, &manifest, &[], Some(Path::new("/admitted/bun")), None, &Scope::Workspace, None, &record, &|| false).unwrap_...
    |         ^^^^^^^------------------------------------------------------------------------------------------------------------ argument #10 of type `&dyn for<'a> Fn(&'a Failure)` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🏭️generated-sources/📦️packages/🦀️rust/../../🦀️.rs:340:8
    |
340 | ...fn prepare(workspace_root: &Path, manifest: &Path, environment: &[(String, String)], runtime: Option<&Path>, contracts: Option<&[(String, Contract)]>, scope: &Scope, records: Option<&Path>, runner: &dyn Runner, cancelled: &dyn Fn() -> bool, explain: &dyn Fn(&Failure)) -...
    |       ^^^^^^^                                                                                                                                                                                                                                       --------------------------
help: provide the argument
    |
185 |         let failure = prepare(&base, &manifest, &[], Some(Path::new("/admitted/bun")), None, &Scope::Workspace, None, &record, &|| false, /* &dyn for<'a> Fn(&'a Failure) */).unwrap_err();
    |                                                                                                                                         ++++++++++++++++++++++++++++++++++++
```
