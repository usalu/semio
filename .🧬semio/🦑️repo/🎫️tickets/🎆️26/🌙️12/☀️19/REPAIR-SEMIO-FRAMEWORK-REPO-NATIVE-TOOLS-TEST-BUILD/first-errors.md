# 🩹 First Errors of `semio-framework-repo-native-tools` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m11 at 2026-12-19T14:47:48Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-library-build-unit-planner -p semio-framework-repo-scheduler-identity -p semio-framework-repo-task-model -p semio-framework-repo-native-tools -p semio-framework-repo-tool-report -p semio-framework-repo-task-cache-status -p semio-framework-repo-cache-status -p semio-repo-cache-gc-in-use -p semio-repo-cache-gc-idle -p semio-framework-repo-doctor -p semio-framework-repo-dependency-facts -p semio-framework-repo-preflight -p semio-framework-repo-discovery -p semio-framework-repo-js-regex -p semio-framework-repo-ecma-command-routes -p semio-framework-repo-semantic-census -p semio-framework-repo-schema-catalog -p semio-framework-repo-agent-clients -p semio-framework-repo-workspace-cleanup -p semio-framework-repo-statutes -p semio-framework-repo-todos -p semio-framework-repo-events -p semio-framework-repo-mcp -p semio-framework-repo-mcp-front`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️native-tools/🧪️tests/🦀️.rs:118)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️native-tools/🧪️tests/🦀️.rs:118:16
    |
118 |     assert_eq!(prepared(&subject, &tools, Some("en")).unwrap_err().key, "receipt");
    |                ^^^^^^^^------------------------------ argument #4 of type `&dyn Fn() -> bool` is missing
    |
note: function defined here
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️native-tools/🦀️.rs:195:8
    |
195 | pub fn prepared(subject: &Subject, tools_root: &Path, language: Option<&str>, cancelled: &dyn Fn() -> bool) -> Result<PathBuf, Refu...
    |        ^^^^^^^^                                                               ----------------------------
help: provide the argument
    |
118 |     assert_eq!(prepared(&subject, &tools, Some("en"), /* &dyn Fn() -> bool */).unwrap_err().key, "receipt");
    |                                                     +++++++++++++++++++++++++
```
