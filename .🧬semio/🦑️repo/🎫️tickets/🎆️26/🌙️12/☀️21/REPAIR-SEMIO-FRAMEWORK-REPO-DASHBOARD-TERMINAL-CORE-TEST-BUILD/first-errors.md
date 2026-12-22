# 🩹 First Errors of `semio-framework-repo-dashboard-terminal-core` (tests)

Workspace `Cargo.toml`, revision `tree-20261221T1200`, checked on g1-m16 at 2026-12-21T16:54:07Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-tool-process -p semio-framework-repo-cli-session-command -p semio-framework-repo-tree -p semio-framework-repo-dashboard-preferences -p semio-framework-repo-dashboard-daemon -p semio-framework-repo-dashboard-daemon-laws -p semio-framework-repo-dashboard-wire -p semio-framework-repo-dashboard-registry -p semio-framework-repo-dashboard-repo-domain -p semio-framework-repo-dashboard-source-view -p semio-framework-repo-dashboard-fleet -p semio-framework-repo-dashboard-inventory -p semio-framework-repo-dashboard -p semio-framework-repo-dashboard-terminal-keys -p semio-framework-repo-dashboard-keymap-editor -p semio-framework-repo-dashboard-labels -p semio-framework-repo-dashboard-language-choice -p semio-framework-repo-dashboard-terminal-fleet-view -p semio-framework-repo-dashboard-feedback -p semio-framework-repo-dashboard-terminal -p semio-framework-repo-dashboard-plane-read -p semio-framework-repo-dashboard-launcher -p semio-framework-repo-dashboard-terminal-laws -p semio-framework-repo-dashboard-terminal-core`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧱️core/../📊️fleet/🦀️.rs:280)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧱️core/../📊️fleet/🦀️.rs:280:42
    |
280 | ...   let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/📊️fleet/origin-lookup.json")).un...
    |                                        ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧱️core/../📊️fleet/🦀️.rs:280)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧱️core/../📊️fleet/🦀️.rs:280:22
    |
280 | ...   let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/📊️fleet/origin-lookup.json")).un...
    |                    ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
```
