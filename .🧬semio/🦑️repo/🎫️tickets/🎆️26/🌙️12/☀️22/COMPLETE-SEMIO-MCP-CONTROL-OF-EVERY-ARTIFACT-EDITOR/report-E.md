# Owner E: compute-on-demand inference

State: implemented, second version. **No Rust or TypeScript of this work has been compiled or run, and no `rustfmt` parse check was possible (not installed).** The coordinator runs the shared builds.

`MCP/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`; `PLUGIN/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

## Behaviour
- `inference_get` and `semio://artifact/{id}/inference/{schema}`: retained result of exactly the current content, else the job already computing it, else a fresh run. Scope `artifacts.read`. The artifact is not written.
- `inference_run` needs `artifactId` and `inferenceSchema`; every other value is optional. `inference_submit` needs `documentId`.
- After 2 s both answer `status: RUNNING` with a `jobHandle` that `job_get`, `job_cancel` and `inference_cancel` accept.
- Budgets are named constants in `MCP/💡️inference/💰️server-budgets/🦀️.rs`. Work units and elapsed time default to 2^53-1, retained totals to 2^32-1.
- A required caller input that is missing is `INPUT_INVALID` with `details.field`, also when only the artifact is named. `inference_list` publishes the payload contract in every listing for services that take caller input.

## End of a run
No fixed end. A run ends when it answers, on cancellation, at the caller's `maximumElapsedMilliseconds` (kept as the name of the explicit deadline), or after `INFERENCE_STALL_MILLISECONDS` = 300 s without a host turn, partial or progress report (`BUDGET_EXCEEDED`, EN/DE). The host still ends any operation after 24 h (`maximumLifetimeMicroseconds`). Job handles are renewed while the run is watched. A guest that spins while yielding host turns counts as moving; only cancellation or a deadline ends it. Hub-executed services keep the hub's `lifetimeMs` cap of 120 s.

## Partial results
A retained service publishes one by returning `terminal: false` with `execution { complete: false, canonical_payload: Some(..) }`. The guest writes the normal result frame as `Running` job output; no WIT or spr change. Above 1 MiB the value is skipped with a `partial-too-large` diagnostic. The host keeps only the newest. `job_get`, `semio://job/{handle}` and `inference_events` show it as `partial`. It is never retained. The host could not receive a second `Running` output before ("changed its admitted output extent"); fixed. `inference_run`'s own `RUNNING` reply does not carry the partial.

## Document transport (third round)
The JSON number array is gone. Request, result and partial are one frame: `SIF1`, u32 little-endian header length, header JSON (the same record with byte members replaced by their lengths), then the bytes (policy, previous state, canonical payload, dependencies; results echo no dependency bytes). Inference wire version 3. **No WIT change**: the job input and outputs in `jobs.wit` are already `list<u8>`.
- The guest parses the header only and reads the canonical payload where it lies in the job input (not copied). Policy, previous state and dependencies are copied a granted piece per turn.
- A final result is handed over in `Running` outputs `SIC1` + at most 1 MiB, the last piece as the job's result; the host collects them (`GuestRelayWakeDriver::reassemble`, cap 1 GiB; a truncated collection fails the declared length). The frame is filled from its sources a granted copy per turn; no second full copy of header plus payload is built.
- `INFERENCE_ALLOCATION_BYTES` 1 MiB -> 1 GiB.
- The cold entry (`wire_artifact_infer_cold`) reads and writes the same frame.
- Reading a document the guest already holds is not possible: inference runs in a fresh origin and actor, so the bytes travel.
- **Composition**: MCP reads every owned member (nested ones too) with `ReadChildHeads` from the artifact's own session guest and sends them as `dependencies` `child:<slot>/<childId>`; the retention digest (`composition_content_stamp`) covers the pair and every member key and bytes. Previously members were read from the inference channel, which never held the document, so they were silently empty. Agreed with owner D.

### Ceiling and limits (from reading the code, not measured)
- Document about 128 MiB: the guest's input backing is one reservation within one turn's capacity grant.
- One dependency (member) must fit one guest turn's capacity grant; a larger one would not advance.
- Partial value above 1 MiB is skipped with `partial-too-large`.
- Host operation totals are 2^53-1 as before; work units and elapsed time default to 2^53-1, caller retained totals to 2^32-1 (items are reached first by very large runs; parsing no longer scales with document size).
- The `ReadArtifact` / `ReadChildHeads` answers from the session guest travel the app channel; their behaviour for documents of tens of MB was not checked.

## Revision and document generation
Neither maps to a counter. The router stores (revision, generation) under the cancellation id, compares them only with themselves (a fresh router per run), and the guest echoes them. The content stamp is a SHA-256 over pack and spr. Derived values: `revision` = the first 13 hex digits of that digest (0 without a document), `documentGeneration` = 0. A retained result is keyed by the full snapshot stamp, so a changed artifact makes it stale.

## Files
Created (under `MCP/💡️inference/`): `💰️server-budgets/🦀️.rs`, `💰️server-budgets/🧪️tests/🟦️.ts`, `💰️server-budgets/🧪️tests/🧫️fixtures/🔣️.json`, `🧪️tests/🔬️on-demand/🦀️.rs`.

Changed:
- `MCP/💡️inference/`: `🦀️.rs`, `README.md`, `🏃️run-handler/{🦀️.rs,📥️result.rs}`, `📤️submit-and-guest-jobs/{🦀️.rs,🧵️worker.rs}`, `🛠️tools-and-resources/🦀️.rs`, `🔭️job-tool-registration-and-hub-read/🦀️.rs`, `🪝️execution-and-job-seams/{🦀️.rs,README.md}`, `✅️request-validation/{🦀️.rs,README.md}`, `🧰️capability-declarations/🦀️.rs`, `🧪️tests/{🔬️quick/🦀️.rs,🔬️inference-jobs/🟦️.ts,retained-reader.test.ts}`
- `MCP/🔭️inference-tools/🦀️.rs` (mounts the on-demand tests), `MCP/README.md`
- `MCP/🧬️schema/`: `🔣️.json`, `🟦️.ts`, `💡️inference-tool-schemas/🦀️.rs`, `🧪️tests/💡️inference-request/🧫️fixtures/🔣️.json`
- Shared, own items only: `MCP/🏠️workspace/💡️inference-facade/retained-guest-results.rs` (running-job registry), `MCP/🏠️workspace/🛂️gateway-backend/🔌️plugin-activation-and-bindings/🦀️.rs` (`root_action_adapter`), `MCP/🖥️ui/🦀️.rs` (`JobAccess::session`), `MCP/🧠️context/🦀️.rs` (passes the session to the resource read)

Second round, also created: `MCP/💡️inference/👁️run-watch/` (watch, partial relay, tests, fixture); `PLUGIN/💡️inference/🚪️gateway/{🧬️schema/💡️partial-result/🔣️.json,🧪️tests/🧫️fixtures/🔣️.json}`.

Second round, changed:
- `PLUGIN/`: `💡️inference/🚪️gateway/{🦀️.rs,🧪️tests/🦀️.rs}`, `⚛️reactor/💼️jobs/💡️infer/🦀️.rs`, `🧩️extension/🚪️retirement/🦀️.rs`, `🖥️host/🔀️post-turn-relay/{📤️output/{🦀️.rs,🧬️schema/🔣️.json,🧪️tests/{🟦️.ts,🧫️fixtures/🔣️.json}},🎟️unit/🎛️controller.rs,🔌️plugin-instance-handle/🦀️.rs}`, `🖥️host/🔔️wake/📃️policy/🦀️.rs`
- `MCP/`, own items: `🔀️dispatch/🔌️channel-port/🦀️.rs`, `🏠️workspace/📨️plugin-artifact-channel/💡️inference-route-and-actions/🦀️.rs`, `🖥️ui/📋️job-registry/🦀️.rs`, `🎫️handles/🦀️.rs`, `🧬️schema/🖥️ui-and-catalog-tool-schemas/🦀️.rs`, `💡️inference/📡️events-cancel-and-approval/🦀️.rs`, `🟦️.ts` (e2e pins type)
- `✏️s/🧑‍💻dev/🤝️mcp-client-e2e/🟦️.ts` (no pinned `workUnits`)

A read of a service with required caller input now names `inference_run`, the input schema and an EN/DE remedy.

Third round, created: `🧰️framework/🔨️modules/🛂️manifest/🧩️contribution/🖼️inference-frame/` (codec, schema, Rust and TS tests, fixture; includes a generated 32 MB document law), `MCP/🧬️schema/📄️artifact-tool-schemas/snapshot-composition-cases.json`.

Third round, changed:
- `🧰️framework/🔨️modules/🛂️manifest/🧩️contribution/🦀️.rs`, `🧰️framework/📦️packages/🦀️rust/🦀️.rs` (exports)
- `PLUGIN/`: `🖥️host/🧭️routers/{🦀️.rs,💡️inference-router/🦀️.rs,📮️plugin-call/🦀️.rs}`, `🖥️host/🔔️wake/📃️policy/🦀️.rs`, `🖥️host/🧪️tests/🔬️artifact-inference-router/🦀️.rs`, `💡️inference/🚪️gateway/{🦀️.rs,🧪️tests,🧬️schema}`, `⚛️reactor/💼️jobs/💡️infer/{🦀️.rs,🧪️tests/🔬️unit/🦀️.rs}` (removed the unused `decode_request`/`encode_result` and their test), `🏗️builder/🔌️program/🛬️lifted/{💡️inference,🚪️gateway}/🦀️.rs`, `🧪️tests/🔬️app-artifact-inference-wire/🦀️.rs`
- `MCP/`: `🧬️schema/{📡️artifact-inference-wire/🦀️.rs,📄️artifact-tool-schemas/🦀️.rs,🟦️.ts,🔣️.json,🧪️tests/💡️borrowed-wire/🔣️.json}`, `🔀️dispatch/{🦀️.rs,🔌️channel-port/🦀️.rs}`, `🐚️channel/🦀️.rs`, `🏠️workspace/{🧩️artifact-app-frames/🦀️.rs,📨️plugin-artifact-channel/{💡️inference-route-and-actions,🔁️exchange-turns,💰️budgets-and-limits}/🦀️.rs,🛂️gateway-backend/🔌️plugin-activation-and-bindings/🦀️.rs,🧪️tests/🔬️quick/{🔗️inference-artifact-binding,📜️every-inference-publishes-a-contract,🏁️child-heads-hub-commit-and-probe-pack}/🦀️.rs}`, `💡️inference/{✅️request-validation,🏃️run-handler,🛠️tools-and-resources}/🦀️.rs`, `💡️inference/👁️run-watch/{🦀️.rs,🧪️tests/🦀️.rs}`
- Plugin test files only, because the transport changed under them: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/🔬️extension-guest-standalone/🦀️.rs`, `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🔨️modules/🏠️host/💡️inferences/📥️route/🧪️tests/🦀️.rs`

## Tests run
None with a result.
- `repo test-file` on the three TypeScript files: exit 75 before any test ran (tool promotion in flight; reported as blocker g1-m14-383).
- My own `cargo check` runs were cancelled while waiting for capacity.
- Shared round 1 and round 2-framework ended in dependency errors before reaching the MCP crates.
- Shared round 3 ended with exit 101/2; a search of its two logs showed no location in inference, wake, relay, MCP or manifest files. It did not show that those crates were reached.
- The third round (transport) has not been compiled at all.
- Only checked: the edited JSON files parse.

## Test commands (all NOT RUN)
1. `repo cargo --store=shared --configuration=prototype -- check --tests -p semio-os-mcp-schema -p semio-os-mcp-workspace -p semio-os-mcp-tools-inference -p semio-os-mcp`, plus the plugin crates of extension, reactor, post-turn-relay and host wake
2. `repo cargo --store=shared --configuration=prototype -- test -p semio-os-mcp-tools-inference`
3. `... -- test -p semio-os-mcp-schema`
4. `... -- test -p semio-os-mcp`
5. The same `test` for the crates that mount: the gateway tests (`PLUGIN/🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧩️extension/🧱️unit-3`, filter `original_inference_gateway`), post-turn-relay (filter `intermediate_outputs` and `actual_native_output`), host wake, and `semio-plugin-host` routers (filter `inference`)
6. `repo test-file` on `MCP/💡️inference/💰️server-budgets/🧪️tests/🟦️.ts`, `MCP/💡️inference/🧪️tests/🔬️inference-jobs/🟦️.ts`, `MCP/💡️inference/🧪️tests/retained-reader.test.ts`, `MCP/🧬️schema/🧪️tests/💡️inference-request/🟦️.ts`, `PLUGIN/🖥️host/🔀️post-turn-relay/📤️output/🧪️tests/🟦️.ts`, `MCP/🧪️tests/🏛️host-driver-policy/implicit-editor-request.test.ts`, `✏️s/🧑‍💻dev/🤝️mcp-client-e2e/inference.test.ts`, `MCP/🧪️tests/🤝️client-journey/🟦️.test.ts`
7. `... -- test -p semio-framework-manifest-contribution` (frame codec), `... -- test -p semio-os-mcp-schema member_digests`, the program crate's `artifact_inference_wire_tests`, the reactor `original_inference_job` tests, the brep `extension-guest-standalone` and wfc bitmap route tests, and `repo test-file` on `🧰️framework/🔨️modules/🛂️manifest/🧩️contribution/🖼️inference-frame/🧪️tests/🟦️.ts`
8. Schema mirror: `repo run @semio-tech/framework-os-mcp-rs:schema-mirror`, then check that `MCP/🧬️schema/🔣️.json` and `🟦️.ts` are unchanged (both were edited by hand)

## Open points
- Every plugin component must be rebuilt: wire version 3 guests and hosts do not interoperate with version 2.
- Services bound to `PACK_BASE64` (wfc 2d, grid2d, bitmap, 3d, grid3d, generation3d, cad aec-building) receive the same JSON body with base64 inside, now as raw frame bytes. The number-array transport is removed; converting those payloads to plain pack bytes is their plugins' change.
- A large result is returned whole in the MCP answer; paging it through a resource handle is not done.
- Members are read only for an artifact with a selected headless guest target. Shell-owned, hub and folder-only documents send none; a service that needs one must refuse (owner D's `artifact-inference.child-missing`).
- The channel keys a member by `slot/childId`, so equal pairs under different owners share a key.
- The over-32 MB law tests the frame codec, not a run through a real guest; no document of that size was run end to end.
- The brep test reads `result.canonical_payload` as bytes although the record field is optional; that predates this work.
- Cancellation during a partial or chunk hand-over is tested at the gateway with a neutral service only.
- No TypeScript oracle validates the partial-result schema.
- The hand edits of `MCP/🧬️schema` may differ from generator output.
- Not verified against real guests, including owner D's plugins.
- The inference crate declares a source boundary of 32 files and 4000 active lines; files were added and it has not been re-counted.
- The on-demand tests bind a neutral artifact kind to a probe artifact and may need adjustment on their first run.
