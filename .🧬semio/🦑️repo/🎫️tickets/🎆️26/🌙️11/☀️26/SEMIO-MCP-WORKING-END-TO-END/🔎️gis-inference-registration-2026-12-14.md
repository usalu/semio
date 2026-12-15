# 🔎 GIS inference_run "original inference service is not registered" (flow-e2e-fast #6)

## Root cause

The gateway (`plugin/💡️inference/🚪️gateway/🦀️.rs:193`, stage 3) resolves the service with `artifact_inference_service(kind, schema)`, which reads the process-global registry `artifact_inference_service_registry()`.

`PluginBuilder::try_build` filled that registry only for `.declare_artifact(...)` declarations (`commit_artifact_declarations` -> `register_artifact_inference_services`). The gis composition (`🌎️hub/🧩️compositions/🌍️gis/🦀️.rs`) declares its map through the old `.artifact(semio_s_artifact_gis_gismap_pdf_export::declaration())`. That declaration does carry `.inference_services([gis_map_inference_service()])`, but the old path only fed the plugin's per-instance runtime registry (`ArtifactRegistrationPlan.inference_services`, used by `wire_artifact_infer_from_cold` and the capabilities listing). So capabilities listed `s.gis.gismap.inference` while the gateway found nothing. Services contributed via `PluginBuilder::contributes` had the same gap. Metadata matched; no name mismatch, no missing declaration.

## Fix

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🦀️.rs`: after `commit_artifact_declarations`, `try_build` registers the inference services of the old `.artifact(...)` declarations and the contributed ones via `semio_plugin_extension::artifact_inference::register_artifact_inference_services` (identical re-registration tolerated, conflicts refused). No catalog regeneration needed.

## Test

`semio_hub_gis::surface_tests::gis_component_assembly_registers_the_executable_gismap_inference_service_for_the_gateway` in `🌎️hub/🧩️compositions/🌍️gis/🧪️tests/🔬️surface/🦀️.rs`: assembles `plugin()` and asserts `list_artifact_inference_services()` contains `s.gis.gismap` / `s.gis.gismap.inference`. Passes (1 passed).

The lib-test build was blocked by two stale calls in `🌎️hub/🧩️compositions/🌍️gis/💡️inference/🧪️tests/🦀️.rs` (`schema::default_document()` moved); repointed to `standards::v1::subsets::any::io::text::snapshot::default_document()`.

## Files

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🦀️.rs` (fix)
- `🌎️hub/🧩️compositions/🌍️gis/🧪️tests/🔬️surface/🦀️.rs` (regression test)
- `🌎️hub/🧩️compositions/🌍️gis/💡️inference/🧪️tests/🦀️.rs` (stale path repair)

## Rebuild

Guest-side change: rebuild the gis component (`repo run semio-hub-gis-component:component:prototype`); other plugins using `.artifact(...)` inference or `contributes` pick it up on their rebuild. Gateway needs no rebuild.
