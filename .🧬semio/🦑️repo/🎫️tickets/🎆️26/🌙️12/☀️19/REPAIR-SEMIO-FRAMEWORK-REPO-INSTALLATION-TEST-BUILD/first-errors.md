# 🩹 First Errors of `semio-framework-repo-installation` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m20 at 2026-12-19T22:07:14Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-tickets-core -p semio-framework-repo-goals -p semio-framework-repo-test-runner -p semio-framework-repo-workspace -p semio-framework-repo-installation -p semio-framework-repo-metrics -p semio-framework-repo-model -p semio-framework-repo-model-entity -p semio-framework-repo-tool-spawn-policy -p semio-framework-repo-cache-elastic -p semio-framework-repo-cache-store -p semio-framework-repo-cache-custody -p semio-framework-repo-cache-budget -p semio-framework-repo-graph-snapshot-records -p semio-framework-repo-graph-verify -p semio-framework-repo-suites-aggregate -p semio-framework-repo-dependency-ownership -p semio-framework-repo-command-generate -p semio-framework-repo-command-examples -p semio-framework-repo-commit -p semio-framework-repo-commit-core -p semio-framework-repo-command-setup -p semio-framework-repo-command-stdio -p semio-framework-repo-command-release`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:240)

```text
error[E0599]: no method named `dispatch_digest` found for struct `Generation` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:240:56
    |
240 | ...   if pending.release_digest.is_none() || pending.dispatch_digest() != digest { return Err(refused("Managed pending dispatcher r...
    |                                                      ^^^^^^^^^^^^^^^ method not found in `Generation`
    |
   ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs:98:1
    |
 98 | pub struct Generation {
    | --------------------- method `dispatch_digest` not found for this struct
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:260)

```text
error[E0599]: no method named `dispatch_digest` found for struct `Generation` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:260:18
    |
260 |         if first.dispatch_digest() != digest {
    |                  ^^^^^^^^^^^^^^^ method not found in `Generation`
    |
   ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs:98:1
    |
 98 | pub struct Generation {
    | --------------------- method `dispatch_digest` not found for this struct
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:263)

```text
error[E0599]: no method named `dispatch_binary` found for struct `Generation` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:263:103
    |
263 | ...est.is_none() || (stable_identity(&next.dispatch_binary()) && !stable_identity(&first.dispatch_binary()))) {
    |                                            ^^^^^^^^^^^^^^^ method not found in `Generation`
    |
   ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs:98:1
    |
 98 | pub struct Generation {
    | --------------------- method `dispatch_binary` not found for this struct
```

## Error 4 (🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:263)

```text
error[E0599]: no method named `dispatch_binary` found for struct `Generation` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:263:149
    |
263 | ...ch_binary()) && !stable_identity(&first.dispatch_binary()))) {
    |                                            ^^^^^^^^^^^^^^^ method not found in `Generation`
    |
   ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs:98:1
    |
 98 | pub struct Generation {
    | --------------------- method `dispatch_binary` not found for this struct
```

## Error 5 (🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:264)

```text
error[E0599]: no method named `dispatch_digest` found for struct `Generation` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:264:70
    |
264 |             write_dispatch(&store, "pendingDispatch", &next.id, next.dispatch_digest())?;
    |                                                                      ^^^^^^^^^^^^^^^ method not found in `Generation`
    |
   ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs:98:1
    |
 98 | pub struct Generation {
    | --------------------- method `dispatch_digest` not found for this struct
```

## Error 6 (🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:265)

```text
error[E0599]: no method named `dispatch_binary` found for struct `Generation` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:265:19
    |
265 |             (next.dispatch_binary(), next.dispatch_digest().to_owned(), true)
    |                   ^^^^^^^^^^^^^^^ method not found in `Generation`
    |
   ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs:98:1
    |
 98 | pub struct Generation {
    | --------------------- method `dispatch_binary` not found for this struct
```

## Error 7 (🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:265)

```text
error[E0599]: no method named `dispatch_digest` found for struct `Generation` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:265:43
    |
265 |             (next.dispatch_binary(), next.dispatch_digest().to_owned(), true)
    |                                           ^^^^^^^^^^^^^^^ method not found in `Generation`
    |
   ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs:98:1
    |
 98 | pub struct Generation {
    | --------------------- method `dispatch_digest` not found for this struct
```

## Error 8 (🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:267)

```text
error[E0599]: no method named `dispatch_binary` found for struct `Generation` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs:267:20
    |
267 |             (first.dispatch_binary(), digest, false)
    |                    ^^^^^^^^^^^^^^^ method not found in `Generation`
    |
   ::: 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs:98:1
    |
 98 | pub struct Generation {
    | --------------------- method `dispatch_binary` not found for this struct
```
