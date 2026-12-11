# Cargo Ingress Workspace Discovery

The reported `membersPlan` refusal is explained by two distinct Rust package manifests that both declare `name = "semio-framework-repo-cargo-request"`:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/📥️request/📦️packages/🦀️rust/Cargo.toml`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/📦️packages/🦀️rust/Cargo.toml`.

The root `Cargo.toml` explicitly lists the second path, and the CLI and OS commands' Rust manifests use it. The root repository metadata declares the broader `🧰️framework/**/📦️packages/🦀️rust/Cargo.toml` source-member pattern. `membersPlan` walks these current source-bound manifests, sorts them, then rejects the second occurrence of a package name. The diagnostic therefore names the build-command path even though the earlier process-launcher path supplies the duplicate.

The process-launcher request is a separate implementation with its own launcher schema and TypeScript inspection modules; it is not safe to delete or rename it based only on the duplicate. No references to that request path were found in the repository search, whereas existing Rust consumers point to the build-command package. This appears consistent with an incomplete concurrent relocation or taxonomy change, but its intent and owner were not established. Resolve both the intended package ownership and all references together; do not weaken the planner's duplicate rejection.

This diagnosis used manifest and planner inspection only; no global installation, workspace mutation, or heavy build was run. The duplicate declarations themselves reproduce the planner's documented duplicate-name predicate, but the original install command was not rerun.
