# 🩹 First Errors of `semio-framework-repo-dashboard-terminal-laws` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-m17 at 2026-12-24T09:17:30Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-framework-repo-dashboard -p semio-framework-repo-dashboard-terminal-keys -p semio-framework-repo-dashboard-keymap-editor -p semio-framework-repo-dashboard-labels -p semio-framework-repo-dashboard-language-choice -p semio-framework-repo-dashboard-terminal-fleet-view -p semio-framework-repo-dashboard-feedback -p semio-framework-repo-dashboard-terminal -p semio-framework-repo-dashboard-plane-read -p semio-framework-repo-dashboard-launcher -p semio-framework-repo-dashboard-terminal-laws -p semio-framework-repo-dashboard-terminal-core -p semio-framework-repo-dashboard-cli -p semio-framework-repo-dashboard-core -p semio-framework-repo-dashboard-launch -p semio-framework-repo-tickets -p semio-framework-repo-tickets-core -p semio-framework-repo-goals -p semio-framework-repo-test-runner -p semio-framework-repo-workspace -p semio-framework-repo-installation -p semio-framework-repo-metrics -p semio-framework-repo-model -p semio-framework-repo-model-entity`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🔗️open-ready/🦀️.rs:16)

```text
error[E0063]: missing field `incarnation` in initializer of `ReadyRequest`
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🔗️open-ready/🦀️.rs:16:87
   |
16 | ...nwrap() { vec![Effect::OpenReady(dashboard_terminal::testing::ReadyRequest { session_id: "ready-task".into(), pid: Some(42), star...
   |                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `incarnation`
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🔗️open-ready/🦀️.rs:98)

```text
error[E0063]: missing field `incarnation` in initializer of `ReadyRequest`
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/../../../🔬️unit/🔗️open-ready/🦀️.rs:98:54
   |
98 |     assert_eq!(dashboard.effects, [Effect::OpenReady(dashboard_terminal::testing::ReadyRequest { session_id: "ready-task".into(), pi...
   |                                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `incarnation`
```
