# 🩹 First Errors of `semio-plugin-job` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m03 at 2026-12-19T07:16:38Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-plugin-program -p semio-plugin-app-builder -p semio-plugin-ownership -p semio-plugin-peer -p semio-plugin-job-child-vcs -p semio-plugin-job -p semio-plugin-host-configuration -p semio-plugin-job-receiving -p semio-plugin-commit-witness -p semio-os-plugin-registry-schema -p semio-plugin-decl-media -p semio-plugin-decl-staged-form -p semio-plugin-decl-views -p semio-plugin-decl-tool-contract -p semio-plugin-decl-reserved-work -p semio-plugin-decl-original-read -p semio-plugin-decl-projection -p semio-plugin-original-job-ownership -p semio-plugin-decl-tool-records -p semio-plugin-decl-clipboard-staging -p semio-plugin-decl-registry -p semio-plugin-decl-emission -p semio-plugin-decl-app -p semio-plugin-decl-natural-file-media`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🏛️reserved/projection-route-tests.rs:2)

```text
error[E0432]: unresolved import `semio_plugin_decl_app::tool_contract::admits_projection_capture_route`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🏛️reserved/projection-route-tests.rs:2:44
  |
2 | use semio_plugin_decl_app::tool_contract::{admits_projection_capture_route, ArtifactToolPublicationLane};
  |                                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no `admits_projection_capture_route` in `tool_contract`
```
