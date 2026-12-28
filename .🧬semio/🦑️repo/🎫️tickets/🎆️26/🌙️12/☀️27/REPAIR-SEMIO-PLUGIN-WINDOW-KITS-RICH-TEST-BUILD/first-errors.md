# 🩹 First Errors of `semio-plugin-window-kits-rich` (tests)

Workspace `Cargo.toml`, revision `tree-20261227T1200`, checked on g1-m16 at 2026-12-27T21:34:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09 -p semio-plugin-tests-20 -p semio-plugin-tests-07-3 -p semio-plugin-tests-05-3 -p semio-plugin-child -p semio-plugin-instance-ladders -p semio-plugin-window-kits -p semio-plugin-window-kits-rich -p semio-plugin-window-config-contract -p semio-plugin-window-config -p semio-plugin-window-config-mutation -p semio-plugin-window-config-registry -p semio-plugin-window-config-replace -p semio-plugin-window-config-original -p semio-plugin-window-transient -p semio-plugin-identity -p semio-plugin-transient-publication -p semio-os-shell -p semio-os-kernel-dsl-derive`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🧱️rich/../📊️table/indexed-cells-test.rs:4)

```text
error: couldn't read `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🧱️rich/../📊️table/indexed-cells.tsv`: No such file or directory (os error 2)
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🧱️rich/../📊️table/indexed-cells-test.rs:4:17
  |
4 |     for line in include_str!("indexed-cells.tsv").lines() {
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🧱️rich/../📊️table/frozen-axis-test.rs:5)

```text
error: couldn't read `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🧱️rich/../📊️table/frozen-axis-fixtures.tsv`: No such file or directory (os error 2)
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🧱️rich/../📊️table/frozen-axis-test.rs:5:17
  |
5 |     for line in include_str!("frozen-axis-fixtures.tsv").lines() {
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
