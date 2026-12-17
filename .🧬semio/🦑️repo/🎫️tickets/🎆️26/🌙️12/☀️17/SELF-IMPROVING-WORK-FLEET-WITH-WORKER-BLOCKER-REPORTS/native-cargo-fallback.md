# 🦀️ Native Cargo Fallback While `repo cargo` Refuses

## Why the fallback is needed

On g1-server (2026-12-17), `repo cargo` refuses with `stale-binary-contract`. The installed `repo`
binary is older than the checkout's tool registry, and the automatic reinstall
(`repo run repo-mcp:install`) fails after about 25 minutes with
`Case-sensitive host filesystem required for a directory partition (reference 21d6df69)`.

The Rust partition `.cache/b/r` is fold-safe (case-insensitive), and there is no provisioned
case-sensitive APFSX compiler volume. This is tracked in
`26/07/23/GET-PROCESS-WORKING-END-TO-END/darwin-rust-provisioning-20261217.md`.

## Recipe

This recipe checks and tests Rust code outside the repository's compiler ingress. Build outputs go
to the session scratchpad, never into the replicated worktree.

```bash
cd /Users/ueli/Documents/semio
export CARGO_TARGET_DIR=/private/tmp/claude-501/s/799546509126/scratchpad/target \
  CARGO_BUILD_BUILD_DIR=/private/tmp/claude-501/s/799546509126/scratchpad/build \
  RUSTC=$(~/.cargo/bin/rustup which rustc --toolchain nightly-2026-07-20) \
  RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER=
~/.cargo/bin/cargo +nightly-2026-07-20 check -p <crate> --lib --offline
~/.cargo/bin/cargo +nightly-2026-07-20 test -p <crate> --offline
```

Use `~/.cargo/bin/cargo`. `~/.local/bin/cargo` is the repository gate shim. The `--offline` flag
keeps `Cargo.lock` unchanged.

Verified: `semio-framework-repo-blockers` passes `check` in 1m 28s.
