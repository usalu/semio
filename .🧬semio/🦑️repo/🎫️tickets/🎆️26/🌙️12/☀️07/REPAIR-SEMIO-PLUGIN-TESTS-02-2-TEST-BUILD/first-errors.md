# 🩹 First Errors of `semio-plugin-tests-02-2` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:22:05Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09 -p semio-plugin-tests-20 -p semio-plugin-tests-07-3 -p semio-plugin-tests-05-3 -p semio-plugin-child -p semio-plugin-instance-ladders -p semio-plugin-window-kits`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧰️tests-02-2/../../🪝️mounts/⏯️wp5-features/🧪️test-hosts/⏯️tool-run/🧱️unit-1/../../../../../🧪️tests/🧪️scrub/🦀️.rs:156)

```text
error[E0425]: cannot find function `document_input_commit_findings` in module `artifact_app_laws`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧰️tests-02-2/../../🪝️mounts/⏯️wp5-features/🧪️test-hosts/⏯️tool-run/🧱️unit-1/../../../../../🧪️tests/🧪️scrub/🦀️.rs:156:43
    |
156 |         let findings = artifact_app_laws::document_input_commit_findings(&case["tree"], &|verb| verbs.contains(&verb));
    |                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `artifact_app_laws`
```
