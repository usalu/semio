# 🩹 First Errors of `semio-framework-repo-dashboard-daemon` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m10 at 2026-12-19T11:02:43Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-dashboard-daemon -p semio-framework-repo-dashboard-daemon-laws -p semio-framework-repo-dashboard-wire -p semio-framework-repo-dashboard-registry -p semio-framework-repo-dashboard-repo-domain -p semio-framework-repo-dashboard-source-view -p semio-framework-repo-dashboard-fleet -p semio-framework-repo-dashboard-inventory -p semio-framework-repo-dashboard -p semio-framework-repo-dashboard-terminal-keys -p semio-framework-repo-dashboard-keymap-editor -p semio-framework-repo-dashboard-labels -p semio-framework-repo-dashboard-language-choice -p semio-framework-repo-dashboard-terminal-fleet-view -p semio-framework-repo-dashboard-feedback -p semio-framework-repo-dashboard-terminal -p semio-framework-repo-dashboard-plane-read -p semio-framework-repo-dashboard-launcher -p semio-framework-repo-dashboard-terminal-laws -p semio-framework-repo-dashboard-terminal-core -p semio-framework-repo-dashboard-cli -p semio-framework-repo-dashboard-core -p semio-framework-repo-dashboard-launch -p semio-framework-repo-tickets`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/📡️status/🦀️.rs:66)

```text
error[E0609]: no field `status_revision` on type `&mut fleet::Watch`
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/📡️status/🦀️.rs:66:26
   |
66 |                 if watch.status_revision.replace(self.revision) != Some(self.revision) {
   |                          ^^^^^^^^^^^^^^^ unknown field
   |
   = note: available field is: `request`
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/📡️status/🦀️.rs:66)

```text
error[E0609]: no field `status_revision` on type `&mut fleet::Watch`
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/📡️status/🦀️.rs:66:26
   |
66 |                 if watch.status_revision.replace(self.revision) != Some(self.revision) {
   |                          ^^^^^^^^^^^^^^^ unknown field
   |
   = note: available field is: `request`
```
