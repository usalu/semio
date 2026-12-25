# 🩹 First Errors of `semio-framework-repo-fleet-status-readers` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-m17 at 2026-12-24T09:19:11Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-framework-repo-scheduler-ticket -p semio-framework-repo-scheduler-tests -p semio-framework-repo-stage-lock -p semio-framework-repo-land-status-command -p semio-framework-repo-land-status -p semio-framework-repo-land-stage-command -p semio-framework-repo-cli-fleet-command -p semio-framework-repo-fleet-worker-report -p semio-framework-repo-fleet-status-reader-replica -p semio-framework-repo-fleet-status-reader-fleet-contract -p semio-framework-repo-fleet-status-reader-fleet -p semio-framework-repo-fleet-status-reader-build-state -p semio-framework-repo-fleet-status-reader-signals -p semio-framework-repo-fleet-status-readers -p semio-framework-repo-fleet-status-reader-context -p semio-framework-repo-fleet-status-reader-workers -p semio-framework-repo-fleet-status -p semio-framework-repo-fleet-worker-memory -p semio-framework-repo-limits-command -p semio-framework-repo-limits-inventory -p semio-framework-repo-prelaunch -p semio-framework-repo-cli-serve-command -p semio-framework-repo-rust-change-command -p semio-framework-repo-cli-test-rust-command`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/📦️packages/🦀️rust/../../🧪️tests/🏗️build-state/🦀️.rs:48)

```text
error[E0061]: this function takes 5 arguments but 6 arguments were supplied
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/📦️packages/🦀️rust/../../🧪️tests/🏗️build-state/🦀️.rs:48:10
   |
48 |     same(offload::read_offload(&cache.join("s"), &cache, &root.join(".cache/f/offload-counters"), None, 0.0, &|| false).expect("offl...
   |          ^^^^^^^^^^^^^^^^^^^^^                                                                               --------- unexpected argument #6 of type `&{closure@🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/📦️packages/🦀️rust/../../🧪️tests/🏗️build-state/🦀️.rs:48:111: 48:113}`
   |
note: function defined here
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🏗️build-state/📦️packages/🦀️rust/../../../🚀️offload/🦀️.rs:86:8
   |
86 | pub fn read_offload(slots: &Path, cache_root: &Path, counters: &Path, available: Option<u64>, now_ms: f64) -> Json {
   |        ^^^^^^^^^^^^
help: remove the extra argument
   |
48 -     same(offload::read_offload(&cache.join("s"), &cache, &root.join(".cache/f/offload-counters"), None, 0.0, &|| false).expect("offload"), expected.at("offload"), "offload");
48 +     same(offload::read_offload(&cache.join("s"), &cache, &root.join(".cache/f/offload-counters"), None, 0.0).expect("offload"), expected.at("offload"), "offload");
   |
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/📦️packages/🦀️rust/../../🧪️tests/🏗️build-state/🦀️.rs:48)

```text
error[E0599]: no method named `expect` found for enum `semio_framework_io_ordered_json::Json` in the current scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/📦️packages/🦀️rust/../../🧪️tests/🏗️build-state/🦀️.rs:48:121
   |
48 | ...nters"), None, 0.0, &|| false).expect("offload"), expected.at("offload"), "offload");
   |                                   ^^^^^^ method not found in `semio_framework_io_ordered_json::Json`
```
