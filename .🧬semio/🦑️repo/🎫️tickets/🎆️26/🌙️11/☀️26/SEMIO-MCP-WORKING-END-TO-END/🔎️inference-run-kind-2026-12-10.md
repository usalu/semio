# inference_run stored kind and guest refusal decoding (2026-12-10)

## Root cause
1. `inference_run` dispatched on the caller-supplied `artifactKind`. `inference_get`/`inference_submit` resolve the stored kind (`document_artifact_kind` -> `select_inference_service`), so a wrong kind reached the gis guest and failed with SIDE_EFFECT_REJECTED.
2. `receive_result` (`plugin/host/routers/plugin-call`) turned a failed `semio.infer` job into `PluginHostError::Plugin("... job failed: <lossy utf8 of the fault bytes>")`. The bytes are the guest's pack-encoded structured Fault, so the client saw raw binary and the code was lost.

## Fix
- Schema-first: `InferenceRunInput` drops `artifactKind`; `artifactId` is now required (the stored kind is authoritative; additionalProperties:false refuses a caller kind). Updated `schema/json`, the generated TS type, TS caller (`mcp/ts`), fixtures, ts tests, flow wasm test, docs.
- `inference_run_handler` resolves via `resolve_document_inference_service` (same path as `inference_submit`); mismatch/undeclared -> NOT_FOUND "no inference service `X` is declared for artifact kind `Y`" before any dispatch. Artifact binding for a service without an artifact-binding contract is skipped instead of refused.
- Bug 2: new `PluginHostError::GuestFault(Box<Fault>)`; `guest_job_failure`/`decode_guest_job_fault` decode canonical JSON, then the pack wire value into `Fault`; undecodable bytes become bounded escaped text. `inference_refusal` passes the guest code through; `map_fault` maps `inference.gateway.refusal` to PRECONDITION_FAILED with en/de remedy.
- Test seam: `HeadlessWorkspace::bind_declared_artifact_kind` (doc-hidden).

## Tests added
- inference quick: `inference_run_refuses_a_service_the_stored_kind_does_not_declare_like_inference_get`, `inference_run_requires_the_artifact_that_owns_the_kind`; existing run tests moved to `artifactId`.
- law fixture row (`inference-service-law.json`), request fixtures (`caller-artifact-kind-refused`, `missing-artifact-id-refused`), ts oracle updates.
- host: `guest-job-failure` (fixture + schema + Rust), mcp: `a_decoded_guest_fault_keeps_its_own_code_and_message_through_the_gateway_mapping` with `guest-fault-refusal.json` and a ts sqlite oracle.

## Results
See the end of this file.
