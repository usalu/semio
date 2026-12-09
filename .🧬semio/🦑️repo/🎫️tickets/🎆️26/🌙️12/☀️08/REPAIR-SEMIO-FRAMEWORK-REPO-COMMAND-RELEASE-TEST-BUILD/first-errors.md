# 🩹 First Errors of `semio-framework-repo-command-release` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m04 at 2026-12-08T13:51:09Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-framework-repo-commit-core -p semio-framework-repo-command-setup -p semio-framework-repo-command-stdio -p semio-framework-repo-command-release -p semio-framework-repo-command-cpp -p semio-framework-repo-command-os -p semio-framework-repo-command-schema -p semio-framework-repo-schema-twins -p semio-framework-repo-schema-parsers -p semio-framework-repo-schema-json-text -p semio-framework-repo-schema-parsers-unowned -p semio-framework-repo-command-context -p semio-framework-repo-command-scale-fixture -p semio-framework-repo-command-code-style -p semio-framework-repo-cargo-ledger -p semio-framework-repo-cargo-growth -p semio-framework-repo-cargo-seeded-lane -p semio-framework-repo-cargo-test-policy -p semio-framework-repo-cargo-jobserver -p semio-framework-repo-cargo-generated-sources -p semio-framework-repo-cargo-base -p semio-framework-repo-cargo-capture -p semio-framework-repo-cargo-lock -p semio-framework-repo-cargo-image-shards`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:12)

```text
error[E0046]: not all trait items implemented, missing: `capture`
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:12:1
   |
12 | impl Runner for Fake {
   | ^^^^^^^^^^^^^^^^^^^^ missing `capture` in implementation
   |
   = help: implement the missing item: `fn capture(&self, _: &str, _: &[std::string::String], _: &std::path::Path) -> Result<(i32, Vec<u8>), semio_framework_repo_command_code_style::Text> { todo!() }`
```
