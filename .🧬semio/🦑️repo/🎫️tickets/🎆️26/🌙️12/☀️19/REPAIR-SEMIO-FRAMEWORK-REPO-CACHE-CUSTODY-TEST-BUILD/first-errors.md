# 🩹 First Errors of `semio-framework-repo-cache-custody` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m03 at 2026-12-19T09:45:11Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-tickets-core -p semio-framework-repo-goals -p semio-framework-repo-test-runner -p semio-framework-repo-workspace -p semio-framework-repo-installation -p semio-framework-repo-metrics -p semio-framework-repo-model -p semio-framework-repo-model-entity -p semio-framework-repo-tool-spawn-policy -p semio-framework-repo-cache-elastic -p semio-framework-repo-cache-store -p semio-framework-repo-cache-custody -p semio-framework-repo-cache-budget -p semio-framework-repo-graph-snapshot-records -p semio-framework-repo-graph-verify -p semio-framework-repo-suites-aggregate -p semio-framework-repo-dependency-ownership -p semio-framework-repo-command-generate -p semio-framework-repo-command-examples -p semio-framework-repo-commit -p semio-framework-repo-commit-core -p semio-framework-repo-command-setup -p semio-framework-repo-command-stdio -p semio-framework-repo-command-release`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🔒️custody/products_retirement.rs:183)

```text
error: couldn't read `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🔒️custody/🧪️tests/products-backing.json`: No such file or directory (os error 2)
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🔒️custody/products_retirement.rs:183:60
    |
183 |         let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/products-backing.json")).unwrap();
    |                                                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
