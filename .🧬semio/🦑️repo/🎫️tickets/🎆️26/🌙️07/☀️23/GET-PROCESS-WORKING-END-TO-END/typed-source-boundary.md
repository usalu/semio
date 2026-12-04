# Typed Operations Source Boundary

The held `98c71af17b50` acceptance snapshot stopped at 18 files and 262,248 bytes against a 262,144-byte limit. Before the ownership change, `repo limits` measured the live tests-01 test closure at 263,532 bytes. The independent media command custody law and its fixtures were mounted in that companion alongside the typed-operation laws.

The media command custody law is now mounted in the runtime-operations companion tests-08-2, which already declares its dependencies. The test source, fixtures and assertions are unchanged. `repo limits` reports tests-01 at 256,041 bytes and no over-limit rows for either companion. `source-boundary-check.mjs`, run using `repo tools exec --light bun`, checks literal source includes, the authored byte and file limits, and exactly one custody-law owner. It reports 17 files and 256,041 bytes for tests-01 and 13 files and 38,020 bytes for tests-08-2. This check is not a replacement for the managed Rust admission and test run.

Coordinated acceptance commands from the repository root:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍎️tests-01/📦️packages/🦀️rust/Cargo.toml' --lib typed_command_full_operation_tests
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/📦️packages/🦀️rust/Cargo.toml' --lib original_failed_media_decoded_source_same_cause_denials_and_full_paid_close
```

Neither managed Rust run was started by this subtask; acceptance is coordinated by the parent task.
