# 🩹 First Errors of `semio-plugin-tests-13` (tests)

Workspace `Cargo.toml`, revision `tree-20261225T1200`, checked on g1-m17 at 2026-12-25T16:52:34Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-tests-mounted-fixtures -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/../🔬️tool-run/🚦️unit/🧪️tests/🦀️.rs:37)

```text
error[E0063]: missing fields `document`, `restate` and `restating` in initializer of `semio_plugin_tests_06::tool_run_support_1::ToyRunJob`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/../🔬️tool-run/🚦️unit/🧪️tests/🦀️.rs:37:31
   |
37 |  let(mut job,heap)=observe!(||ToyRunJob{unit:OriginalToyUnit::new(),emission:OriginalToyEmission::new(),phase:0,batch_units:0,scan:0...
   |                               ^^^^^^^^^ missing `document`, `restate` and `restating`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🧸️toy-job-ticks-abort-and-finalize/🦀️.rs:7)

```text
error[E0063]: missing fields `document`, `restate` and `restating` in initializer of `semio_plugin_tests_06::tool_run_support_1::ToyRunJob`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥭️tests-13/../../🪝️mounts/👥️wp3-owners/🧪️test-hosts/👷️job/🧱️unit-3/../../../../../🧪️tests/🔬️tool-run-part-1/🧸️toy-job-ticks-abort-and-finalize/🦀️.rs:7:518
  |
7 | ...ity);writer.payload(vec![b'x';8192]);ToyRunJob{unit:OriginalToyUnit::new(),emission:OriginalToyEmission::new(),phase:0,batch_units...
  |                                         ^^^^^^^^^ missing `document`, `restate` and `restating`
```
