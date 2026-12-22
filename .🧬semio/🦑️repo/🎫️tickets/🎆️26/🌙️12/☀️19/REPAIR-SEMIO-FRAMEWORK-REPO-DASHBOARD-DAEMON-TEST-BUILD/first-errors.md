# 🩹 First Errors of `semio-framework-repo-dashboard-daemon` (tests)

Workspace `Cargo.toml`, revision `tree-20261221T1200`, checked on g1-m16 at 2026-12-21T16:54:07Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-tool-process -p semio-framework-repo-cli-session-command -p semio-framework-repo-tree -p semio-framework-repo-dashboard-preferences -p semio-framework-repo-dashboard-daemon -p semio-framework-repo-dashboard-daemon-laws -p semio-framework-repo-dashboard-wire -p semio-framework-repo-dashboard-registry -p semio-framework-repo-dashboard-repo-domain -p semio-framework-repo-dashboard-source-view -p semio-framework-repo-dashboard-fleet -p semio-framework-repo-dashboard-inventory -p semio-framework-repo-dashboard -p semio-framework-repo-dashboard-terminal-keys -p semio-framework-repo-dashboard-keymap-editor -p semio-framework-repo-dashboard-labels -p semio-framework-repo-dashboard-language-choice -p semio-framework-repo-dashboard-terminal-fleet-view -p semio-framework-repo-dashboard-feedback -p semio-framework-repo-dashboard-terminal -p semio-framework-repo-dashboard-plane-read -p semio-framework-repo-dashboard-launcher -p semio-framework-repo-dashboard-terminal-laws -p semio-framework-repo-dashboard-terminal-core`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/📊️fleet/🦀️.rs:385)

```text
error[E0502]: cannot borrow `clients` as mutable because it is also borrowed as immutable
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/📊️fleet/🦀️.rs:385:26
    |
372 | ...   let observed: Vec<_> = clients.iter().filter(|(_, client)| client.fleet.as_ref().unwrap().sent.is_some()).map(|(id, _)| id).c...
    |                              ------- immutable borrow occurs here
...
384 | ...   for id in observed {
    |                 -------- immutable borrow later used here
385 | ...       let client = clients.get_mut(&id).unwrap();
    |                        ^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
```
