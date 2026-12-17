# Real GIS Projection Guest Law

The in-owner test semio-os-mcp-plugin-runtime::plugin_artifact_channel::exchange_turns::projection_gis_tests::gis_projection_capture_acknowledgement_and_cancellation_on_real_guest uses the real published GIS map editor, production host and operation policies, and the existing exchange_sequenced_scoped path. It is explicitly ignored in ordinary test runs because it requires a published GIS component. The explicit invocation below fails if that component is unavailable.

The law checks Begin, early ACK refusal without losing the capture, polling to Ready, the exact receipt, bounded contiguous pages to terminal, equality with the unedited GIS genesis Pack, paid ACK, a second Begin and paid cancellation, and terminal guest Source retirement. Both fixture receipts use the same session nonce and distinct counters.

The fixture schema was validated with the independent Ajv oracle projection-gis-oracle.mjs; the Rust source and registration parse with tree-sitter. Neither compilation nor the actual guest law has run. The native launcher and matching GIS component must be published before invoking the exact repo test target above. Pack equality is an explicit contract assertion and still requires its first native verdict.

After the native launcher and matching GIS component have been published, run the ignored law explicitly:

```sh
repo cargo --store=shared --configuration=prototype -- test -p semio-os-mcp-plugin-runtime --lib plugin_artifact_channel::exchange_turns::projection_gis_tests::gis_projection_capture_acknowledgement_and_cancellation_on_real_guest -- --ignored --exact --nocapture
```

The managed `repo test-rust` selector must not be used as evidence for this ignored test: an ignored test can produce an otherwise successful test run.

The law is ignored by ordinary tests and its explicit invocation above selects the exact ignored case. One 300-second ActivationScope deadline is shared by component preparation, activation, and every sequenced command; each command also checks the same deadline before starting. This prevents 4096 independent command wall budgets from accumulating. Normal cancellation remains active. The deadline is not a hard process kill: component preparation and terminal guest teardown still depend on their existing cooperative implementations. The fixture oracle and Rust grammar check pass; native execution remains pending.

Preflight: invoke with the environment returned by `gis-isolated-probe.py::native_environment(gis_model, stdio_model)` from the repository root, using freshly published, verified prototype model directories. It supplies `SEMIO_REPO_ROOT`, `SEMIO_PLUGIN_CATALOG`, `SEMIO_MCP_COMPONENT_MODELS` (manifest `mode: prototype`), and `SEMIO_LANGUAGE`. `repo cargo --configuration=prototype` resolves `SEMIO_BUILD_MODE=prototype`; the compiled catalog reader uses `env!("SEMIO_BUILD_MODE")`, so a release SDK cannot consume a prototype model manifest. A conflicting ambient build mode is refused by the repo Cargo policy. The native load cases use `-p semio-os-mcp-workspace --lib gis_native_load::a_gis_map_genesis_document_loads_within_the_native_load_budget -- --exact --nocapture` and the corresponding `a_gis_terrain_genesis_document_loads_within_the_native_load_budget`; require the `[gis-native-load]` measurement because missing model discovery causes a skip with a successful test result. Optional `SEMIO_GIS_NATIVE_LOAD_REPORT` writes a single case measurement and must point inside the ticket generated folder. No native test was run during preflight.
