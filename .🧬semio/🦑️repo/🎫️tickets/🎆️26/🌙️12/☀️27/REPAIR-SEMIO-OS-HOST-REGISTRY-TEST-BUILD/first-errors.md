# 🩹 First Errors of `semio-os-host-registry` (tests)

Workspace `Cargo.toml`, revision `tree-20261227T1200`, checked on g1-m16 at 2026-12-27T22:14:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os -p semio-os-host-workflow -p semio-os-host-media-raster -p semio-os-host-registry -p semio-os-component -p semio-os-host-instance -p semio-os-scale-fixture -p semio-framework-print -p semio-framework-print-tectonic-custody -p semio-framework-print-tests -p semio-framework-course -p semio-framework-course-presence -p semio-framework-course-primitives-tests -p semio-framework-course-tests-runs -p semio-framework-course-tests -p semio-framework-course-tests-support -p semio-framework-course-schema -p semio-framework-server -p semio-framework-server-authority -p semio-framework-server-presence -p semio-framework-server-storage -p semio-framework-server-throttle -p semio-framework-server-policy -p semio-framework-server-contract`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🖥️host/🗂️registry/../🧪️tests/🔬️registry-unit/🦀️.rs:22)

```text
error[E0063]: missing field `utility_groups` in initializer of `semio_framework::AppDefinition`
  --> 🧰️framework/🛍️products/💻️os/🖥️host/🗂️registry/../🧪️tests/🔬️registry-unit/🦀️.rs:22:19
   |
22 |         let app = AppDefinition {
   |                   ^^^^^^^^^^^^^ missing `utility_groups`
```
