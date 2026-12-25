# 🩹 First Errors of `semio-plugin-tests-11` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T11:01:42Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-tests-mounted-fixtures -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🪪️codec-binding/../../../../🧪️tests/🪪️codec-binding/🦀️.rs:10)

```text
error[E0063]: missing field `io_entries` in initializer of `ArtifactDeclaration`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍒️tests-11/../../🪝️mounts/📜️wp2-declaration/🧪️hosts/🪪️codec-binding/../../../../🧪️tests/🪪️codec-binding/🦀️.rs:10:5
   |
10 |     ArtifactDeclaration {
   |     ^^^^^^^^^^^^^^^^^^^ missing `io_entries`
```
