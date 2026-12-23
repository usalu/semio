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


## Round 4: inferences read the head, not genesis (not compiled, not run)

**Bug.** `ReadDocument`'s `.spk` pack is the genesis snapshot; every edit lives in the `.spr` log. Every artifact-bound inference therefore computed from the state at creation.

**Fix.** The guest answers the head pack (`ReadState` part `pack`, raw bytes, with `at`); the host binds it (`AppCommand::ReadSnapshotPack`), members use `document_pack_bytes()` (already head). `inference_run`/`inference_get` take `at`; the retained-result digest is that of the head content; up to 4 results per artifact/service stay retained so an undo answers from memory. Probe documents answer their open store's head (no `at`).

**One binding path.** Two encodings: `artifact-pack-bytes` (body is the pack) and `artifact-pack-member` (body is the caller's JSON, pack travels as dependency `document:pack`, read with `semio_plugin::inference_document_pack`). Removed: `artifact-pack-base64`, `ArtifactDocumentPayload`, `plugin/💡️inference/🫴️receiving/` with its script command and Nx targets. A required binding now always needs `artifactId`. No reader needed history, so no `spr` travels any more.

Readers moved: flow brep evaluation, generation3d geometry, process3d preview, wfc bitmap (retained route now receives the pack only; `📥️route/🧪️tests/stamps.json` deleted with the history checks it pinned), wfc 2d/grid2d/3d/grid3d request types and contracts.

**Open: wfc 2d, grid2d, 3d, grid3d have no cold executor** (they are `routed_inference` metadata plus a `ToolJobFactory` that nothing registers outside tests), so `inference_run` on them cannot run. This predates this change; they were not made runnable.

### Other readers of `ReadDocument`
| Reader | Verdict |
|---|---|
| `artifact_snapshot`, `semio://artifact/{id}` (`workspace/🪪️headless-workspace-state` `artifact_body`) | showed the genesis pack as content: field renamed `packBase64` → `genesisPackBase64`, capability description says it is not the current state, `artifact_state` is |
| `artifact_export` (`workspace/🗿️artifact`) | correct: replays in the guest |
| `artifact_validate` (`gateway-backend/🧩️artifact-creation-and-routing` `validate_artifact_pair`) | correct: replays the pair |
| history hub bind, approval commit (`🕰️artifact-history`, `💡️inference/📡️events-cancel-and-approval`) | correct: load the pair |
| folder persist, hub relay, content stamp of the pair | correct: identity/persistence of the pair |
| inference binding | was wrong, fixed |
| hub-executed inference (hub server side) | **not checked** |

### Oversized member
A member (dependency, policy, previous state) larger than any turn's capacity grant seen by the job now fails with `inference.member-too-large: member `<name>` has <n> bytes, one turn grants <m>` (`BudgetExceeded`, EN/DE remedy) instead of stalling. Taking the member in parts is not done. Note the document pack is now such a member (it was borrowed from the frame under `artifact-pack-bytes`, which is unchanged).

### Reading a large document from the session guest
Path: `ReadSnapshotPack` → `ReadState` → the guest encodes the snapshot → `AppFrame::State` pages → host. Found limits: guest linear memory 512 MiB (refusal at 85 %), 60 s wall budget per command (`COMMAND_RESUME_WALL_BUDGET`); the 8 MiB `COMMAND_MAXIMUM_BYTES` applies to host → guest only. No response byte cap was found, but the response path was not traced to the end and **no test was added**.

### Proof
- `💡️inference/🧪️tests/🔬️on-demand`: `an_edit_is_reflected_and_an_undo_answers_the_earlier_result` (probe document, scripted channel). There is no per-service edit/undo law: all services take the same bound pack.
- `all-editors.mjs`: new step `inferenceReflectsEdit` (only `node --check`ed).

### Commands to run (none were run)
`repo cargo check` for `semio-framework`, `semio-plugin`, the MCP workspace crates, `semio-framework-os-kernel`, and the wfc (×5), flow brep, generation3d, process3d and gis plugin crates; their `test` targets; TS typecheck of the MCP and shell-channel packages; the schema mirror check; `node all-editors.mjs --rerun`. The catalog description of `artifact.snapshot` changed, so catalog hash fixtures may need regenerating.

## Round 5

Nothing in this round was compiled or run (no own builds). `MCP/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`.

### 1. `artifact_snapshot` and `semio://artifact/{id}` return the current state
- `content.packBase64` = the current snapshot pack (probe store head, else `ReadSnapshotPack` of the installed program). `packBytes` is its length.
- `genesisPackBase64` is gone. The pack the event log replays onto is still needed (export comparison, hub checkpoint pair), now `historyBasePackBase64` / `historyBasePackBytes`, described in the schema as "not the current state". `sprBase64` unchanged. `contentStamp` still digests base pack + spr.
- A value over 256 KiB is replaced inside `untrusted.content` by a paged summary (`semio://result/{sha256}/{page}`), so the provenance stays. Unit test `an_oversized_pack_is_paged_inside_its_untrusted_envelope`.
- Behaviour change: a document that no installed program or probe store holds now answers `PLUGIN_UNAVAILABLE` (EN/DE) instead of bytes.
- `MCP/`: `🏠️workspace/🪪️headless-workspace-state`, `🗿️artifact`, `🧠️context`, `🧬️schema/{📄️artifact-tool-schemas,🛡️untrusted-content-schemas,🔣️.json,🟦️.ts}`, `🏠️workspace/{🧬️schema,🔗️remote}`, `🟦️.ts`, `🧪️tests/{🔄️end-to-end,🤝️client-journey}`, `📦️packages/🦀️rust/📜️script.ts`, `💡️inference/🧰️capability-declarations`, READMEs.

### 2. Hub server: it had the same genesis mistake
`map_base` (`🌎️hub/💡️inference/🏃️runtime/🛣️routes`) handed the checkpoint pair's `pack` to submit, compare, approve and undo; that pack is `envelope.vcs.genesis.pack()`. New port method `current_parent(pack, spr)` (`🌎️hub/💡️inference/🔗️binding`, GIS implementation in `🌎️hub/🧩️compositions/🌍️gis/💡️inference`) replays the log; `map_base` uses it.
- Not tested: no law builds an edited pair and checks the GIS implementation; the echo binding only implements the port.
- Open (not changed): after an approval the published pair is genesis = the head the commit started from plus the new edit, so earlier history is not in that checkpoint.

### 3. Paging of large inference results: done (rounds 2–3, was missing from this report)
`MCP/🖥️ui/📄️paged-result` (+ fixture and tests): any answer member over 256 KiB of `inference_run`, `inference_get`, the inference resource, `job_get`, `job_cancel` and `semio://job/` becomes a summary with `semio://result/{sha256}/{page}`; pages are readable only by the session that got the summary; the store holds 512 MiB, oldest first out. A failed run's partial payload over the limit is omitted with `payloadOmitted: true`.

### 4. Large reads from the guest: the true limit is 8 MiB, not 128 MiB
Path: `ReadSnapshotPack` → guest `read_state` → one `AppFrame::State` → `PendingResponsePage::admit_frame`, which refuses a frame over `COMMAND_MAXIMUM_BYTES` = `GUEST_HOST_ANSWER_CEILING_BYTES` = 8,388,608. There is no paging on this leg.
- So a guest-held document whose pack (or, for a live session's `ReadArtifact`, pack + spr) exceeds 8 MiB minus a few bytes of framing cannot be read: not by `artifact_snapshot`, not by the resource, not by an inference binding. The 128 MiB I named bounds the later host job copy only and is never reached. `ReadChildHeads` has the same ceiling for all members together.
- It was reported as `channel.not-wired`. Now `channel.answer-too-large` → `BUDGET_EXCEEDED` with `details.limitBytes` and EN/DE remedy (test in `🏠️workspace/🧪️tests/🔬️quick/🤖️headless-agent-and-pending-exchanges`).
- Raising it needs a chunked read across guest and host. Not done.
- Probe documents are read in the host and are not subject to it.
- Above 16 MiB a process-shard transport may refuse the frame first with its own error; not traced further.

### 5. Regenerating catalog/descriptor fixtures
`repo run workspace:components -- describe wfc procedural`
Those two committed descriptors (`🌎️hub/🧩️compositions/{🀄️wfc,🌀️procedural}/🧩️component/{🔣️.json,🛂️.descriptor.semio}`) still declare `artifact-pack-base64`, which the framework no longer has. Run after the components compile. No checked-in fixture copies the changed `artifact.snapshot` description, so there is no other catalog hash to regenerate from that.

### Commands (not run)
`repo cargo check`/tests for the MCP crates (`workspace-host`, `gateway-tools`, port), `semio-hub-inference-binding`, `semio-hub-inference-runtime`, `semio-hub-gis`; MCP TypeScript typecheck and `🤝️client-journey` tests; schema mirror check; the `describe` above.

## Round 6: chunked state reads, history across approvals, unheld documents

Nothing in this round was built or run (no `repo` command, per the coordinator). Only the edited JSON schema mirror was parsed.

### 1. Chunked reads across guest and host
- `📡️spr/🧵️channel/🪓️chunked-read` (new): `ChunkedValue` (guest), `ChunkedReadJoin` (host), `CHUNKED_READ_BYTES` (4 MiB), `CHUNKED_READ_TOTAL_MAX_BYTES` (512 MiB), `encode/decode_document_files`.
- No wire change, app channel stays 26: the `ReadState` query takes `offset`/`length`/`release`; the answer is a header line `{total, revision, sha256}` plus raw bytes. Without `offset` the answer is as before (the TS reader is unaffected).
- Guest `read_state`: every part, plus `files` (pack + log as one value) and `ops`. The held value is dropped after the last piece, on `release`, or by the next chunked read that does not match its key or revision. A revision change with no further chunked read keeps it until then.
- Host `read_state_whole`: joins, verifies the digest, restarts on a change (4 attempts, then `channel.read-kept-changing` → `REVISION_CONFLICT`, retryable, EN/DE), reports progress and checks cancellation per piece.
- `ReadDocument` could exceed the 8 MiB frame as well: `read_artifact_pair` now reads part `files` in pieces. `ReadSnapshotPack` and `ReadDecodedState` use the same path. `AppCommand::ReadDocument` stays on the wire for other hosts (space runner), which are still limited to one frame.
- Laws: `🪓️chunked-read/🧪️tests` (fixture pieces and digest, 33 MiB value, change underneath, wrong digest). No end-to-end guest/host test.

### 2. History across an approval
- Cause: the committer mounted the parent Store from the head snapshot alone, so the published pair started there.
- Fix: `InferenceMapBaseV1.history` carries the checkpoint pair; new kernel `store_from_pair`; the GIS `member_stores` mounts the parent Store over that log. Drawing and value members are derived and not published, as before.
- Also fixed, introduced by my round 5 change: the undo check compares the base's head-pack digest with `after_base_digest`, which was still the published pack (genesis) digest, so undo after approval would always conflict. Both are now the head-pack digest.
- Laws: `store_from_pair_extends_the_history_it_was_opened_over` (earlier edit listed, both edits undone), GIS `an_edited_checkpoint_pair_is_read_at_its_head_and_keeps_its_history` (also the edited-pair test for `current_parent`). Checkout of an earlier checkpoint after approval is not tested, and no test drives the whole hub approval then `history_get`.
- Risks to check when it compiles: `store_from_pair` runs under `resolve_ready` in `member_stores` and panics if `ArtifactStore::new` ever pends; durable group recovery over a Store that already holds history is unverified; `committed-publication-laws` now builds the after-base from the head pack.

### 3. Documents no installed program holds
- `semio://artifact/{id}` and `artifact_snapshot` answer `historyBasePackBase64` + `sprBase64` (the log holds the ops; a text rendering of them needs the program) and omit `packBase64`/`packBytes`; `packUnavailable` carries `PLUGIN_UNAVAILABLE` EN/DE. Schema, JSON mirror, TS type and README follow. Validation and export still fail with `PLUGIN_UNAVAILABLE`.
- Test: `a_document_no_installed_program_holds_keeps_its_stored_history_readable`.

### Commands to run (none run)
- `repo cargo test -p semio-os-channel chunked_read`
- `repo cargo check -p semio-os-kernel -p semio-plugin -p semio-os-mcp -p semio-os-mcp-workspace`
- `repo cargo test -p semio-os-store-tests-04 store_from_pair`
- `repo cargo test -p semio-hub-gis an_edited_checkpoint_pair`
- `repo cargo test -p semio-hub-inference-laws` (approval, publication and undo laws)
- `repo cargo test -p semio-os-mcp a_document_no_installed_program_holds`
- the schema mirror check as in the earlier rounds

## Round 7: the flagged points (not compiled, not run)

`MOD/` = `🧰️framework/🛍️products/💻️os/🔨️modules/`.

1. `member_stores` no longer uses `resolve_ready`. It is a blocking function with a `cancelled` check, run by the committer through `tokio::task::spawn_blocking`, outside the documents lock. A dropped approval sets the flag; a mount counter keeps the capacity limit. `store_from_pair` takes the same check. The check sits between stages: one long parse or replay is not interrupted and reports no progress.
2. Durable group recovery over a store with history was wrong: published decisions were neither at `Base` nor `Post`, so every later mount failed with `InvalidFrontier`.
   - A decision whose parent edit the parent store's history already lists is now `AlreadyApplied`.
   - Before a new approval over an advanced base, the committer closes the published stores and mounts them from the latest checkpoint, so a journaled decision is always made against stores that a restart can rebuild.
   - After a mount and recovery the request now re-enters preparation instead of continuing in `Recovered` with its own identity against the old receipt.
   - Test: the committed-publication law now gives the undo the published pair as history, so it retires, remounts and recovers over history.
3. The guest drops the kept chunk value when the source revision moved after a command, after 8 other commands (`CHUNKED_READ_IDLE_COMMANDS`), and at the first retained-field step of instance close. A change made without a channel command is seen at the next command.
4. The space runner reads its document with the chunked `ReadState` (part `files`), with up to 3 restarts and cancellation between pieces. It reports no progress for this read. Test: `a_node_document_over_one_answer_is_read_back_in_pieces`.
5. Tests:
   - `an_earlier_checkpoint_is_checked_out_after_an_edit_made_over_a_reopened_pair` (store level).
   - The hub law asserts that the approved document's history lists the approval. There is no test that calls the MCP `history_get` tool after a hub approval: that needs a running hub and a built guest.
   - `a_document_read_in_small_pieces_from_a_real_guest_joins_whole`: real `gis` component, real channel and host, 64 byte pieces; `#[ignore]`.

Also found: another machine's rewrite of `MOD/📡️spr/🧵️channel/🦀️.rs` and of the reactor app trait had removed my `chunked_read` module lines and doc; both are restored. Check them again after the load-type move lands.

Correction (round 8): `durable-group/🧪️tests/🔬️unit/` IS mounted, by `semio-os-store-durable-group-tests` (`🧪️tests/🥧️companion`, a workspace member). The earlier statement that no crate mounts it was wrong.

### Files
- `MOD/📡️spr/{🧵️channel/🪓️chunked-read, 🧵️channel/🦀️.rs, 🦀️.rs}`
- `MOD/🔌️plugin/{🧵️instance/🔌️plugin-app-impl, ⚛️reactor/🔌️app, ⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange, 🪜️maintenance-ladder/📥️staging/🔒️close-ladder}`
- `MOD/🏃️run/{🏃️space-runner, 🦀️.rs, 🧪️tests/🔬️unit}`
- `MOD/🏪️store/{⚙️engine/🗄️stage/📥️lifted/🗄️durable-group, 🧩️composition/🗄️durable-group/{🦀️.rs,🛠️map-assembly-recovery-completion}, 📦️codec/🏭️factory/📥️lifted/🏪️store, 🧪️tests/🌌️bin-04}`
- `MOD/🌉️mcp/🏠️workspace/{🧩️artifact-app-frames, 🧪️tests/⏱️gis-native-load}`
- `🌎️hub/💡️inference/{🔗️binding, 🏃️runtime/{🔐️committer, 🧱️document-preparation, 📕️commit-and-close, 🧪️tests/{🏛️laws/📦️packages, 🔬️unit/📮️committed-publication-laws}}}`
- `🌎️hub/🧩️compositions/🌍️gis/💡️inference`

### Test commands (all NOT RUN)
1. `repo cargo check --tests -p semio-os-channel -p semio-os-store-engine-stage -p semio-os-store-durable-group -p semio-os-store-codec-factory -p semio-plugin-reactor-app -p semio-plugin-instance-app -p semio-plugin-instance-ladders -p semio-plugin-runtime-exchange -p semio-plugin -p semio-os-run -p semio-os-mcp -p semio-os-mcp-workspace -p semio-hub-inference-binding -p semio-hub-gis -p semio-hub-inference-committer -p semio-hub-inference-runtime -p semio-hub-inference-laws`
2. `repo cargo test -p semio-os-channel chunked_read`
3. `repo cargo test -p semio-os-run`
4. `repo cargo test -p semio-os-store-tests-04 reopened_pair`
5. `repo cargo test -p semio-os-store-tests-04 store_from_pair`
6. `repo cargo test -p semio-hub-gis an_edited_checkpoint_pair`
7. `repo cargo test -p semio-hub-inference-laws`
8. `repo cargo test -p semio-os-mcp-workspace a_document_read_in_small_pieces -- --ignored` (needs the built `gis` component)

## Round 8: recovery laws, unmounted tests, cancellation (not compiled, not run)

- No new test crate: the unit laws are already mounted (see the correction above). Whether they compile against the current API is unverified. A name scan of the five included files found no identifier that no `.rs` file defines; it does not check signatures.
- New file `durable-group/🧪️tests/🔬️unit/🔁️recovery-over-history-laws/🦀️.rs`: `a_decision_the_reopened_parent_history_lists_is_already_applied`, `a_restart_between_two_approvals_skips_the_published_one_and_replays_the_journaled_one`. `bound_three` gained `bound_three_from(first)`; stale `crate::os_spr::` paths in the unit root are now `semio_os_spr::`.
- `store_from_pair` takes `dialect: Option<ArtifactDialect>`, used when the history names none (recovery needs a parent identity); the hub passes the GIS map dialect.
- Two tests in the unit root are behind the test crate's `durable-group-testing` feature, which is off by default.
- Cancellation inside one parse or replay: NOT done. The store has no `*_controlled` variant of the pair parse. Its only incremental decode is the retained hydration ladder (`🧾️document/📜️history/💧️hydration`), which needs a step context, grants and a retirement ladder; `member_stores` does not use it. `store_from_pair` now asks `cancelled` after decoding the history, after parsing and replaying it, and before seeding the replica.

### Test files that no crate mounts (static scan of `#[path]`, `include!`, `mod`, manifest paths)

None covers code of this ticket, so none was mounted. `MOD/🏪️store/🧩️composition/🗄️durable-group/🚢️map-assembly-commit-and-publication-steps/` is an unmounted duplicate of the mounted `🚢️commit/🚢️map-assembly-commit-and-publication-steps/`; the two sources differ. The `replay/*-tests.rs`, `📸️export/🧪️tests.rs`, `commit-tests.rs` and `👥️space-member` tests are referenced only by a script of another ticket.

Store:

- `MOD/🏪️store/⚙️engine/🌿️branch/commit-tests.rs`
- `MOD/🏪️store/🎞️projection/🧬️schema/🧪️tests/🦀️.rs`
- `MOD/🏪️store/📦️codec/🧬️owned-schema/♻️issuers/🧪️tests/🦀️.rs`
- `MOD/🏪️store/🔁️replay/🎮️operation/🧬️native/🔗️history/📜️report/🧪️tests/🦀️.rs`
- `MOD/🏪️store/🔗️backbone/ack-preflight.rs`
- `MOD/🏪️store/🕰️history/🎮️command/🧪️tests/🦀️.rs`
- `MOD/🏪️store/🕰️history/🏁️replay/abort-tests.rs`
- `MOD/🏪️store/🕰️history/🏁️replay/checkout-command-tests.rs`
- `MOD/🏪️store/🕰️history/🏁️replay/checkout-tests.rs`
- `MOD/🏪️store/🕰️history/🏁️replay/checkpoint-command-tests.rs`
- `MOD/🏪️store/🕰️history/🏁️replay/checkpoint-tests.rs`
- `MOD/🏪️store/🕰️history/🏁️replay/🧪️tests/🦀️.rs`
- `MOD/🏪️store/🚪️io/💾️binary/📸️export/🧪️tests.rs`
- `MOD/🏪️store/🧩️composition/👥️space-member/🧪️tests/🎮️native-vcs/🦀️.rs`
- `MOD/🏪️store/🧩️composition/👥️space-member/🧪️tests/🤝️handoff/🦀️.rs`
- `MOD/🏪️store/🧩️composition/🗄️durable-group/🚢️map-assembly-commit-and-publication-steps/🧪️tests/🔐️lease-publication/🦀️.rs`
- `MOD/🏪️store/🧩️composition/🚪️open/🏭️operation/📏️birth/🧪️tests/📥️snapshot-input/🦀️.rs`
- `MOD/🏪️store/🧩️composition/🚪️open/🏭️operation/🧪️tests/🦀️.rs`
- `MOD/🏪️store/🧩️composition/🪪️member-facets/🧪️tests/🦀️.rs`
- `MOD/🏪️store/🧾️document/📜️history/💧️hydration/🧪️tests/🪙️fold-law/🦀️.rs`

Hub:

- `🌎️hub/🏗️bootstrap/🔌️document-socket/📦️original-source/verified-payload.rs`
- `🌎️hub/🏗️bootstrap/🔌️document-socket/📦️original-source/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🏗️loader/🏭️factory-assets/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🏗️loader/🛡️preflight/🧪️tests/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🏗️loader/🧩️mixed-candidate/📦️bundle-binding/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🏗️loader/🧩️mixed-candidate/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/📚️verified-catalog/🎯️creation-preference/🧪️tests/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧩️plugin-module/👥️grouped/🧪️tests/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️factory-roster/🧪️tests/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-package/🧪️tests/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🔏️owner/🏠️durable/🧪️tests/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🔏️owner/🧪️tests/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🧪️tests/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️mixed-bundle/🔏️generation/🧪️tests/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️mixed-bundle/🧪️tests/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️release-witness/🧪️tests/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️selected-member/🧪️tests/🦀️.rs`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧾️descriptor/💾️retained-assets/🧩️grouped-module/🧪️tests/🦀️.rs`
- `🌎️hub/🧩️compositions/🏗️fem/🧪️tests/🔬️page-ingress/🦀️.rs`

### Test commands (NOT RUN)

- `repo cargo test -p semio-os-store-durable-group-tests`
- `repo cargo test -p semio-os-store-durable-group-tests --features durable-group-testing`
- `repo cargo check --tests -p semio-os-store-codec-factory -p semio-os-store-tests-04`; then `repo cargo test -p semio-os-store-tests-04 an_earlier_checkpoint_is_checked_out`

## Round 9: first compiles and test runs (plain Cargo)

This supersedes the "not compiled, not run" notes above for the points listed here.

Test results:
- `semio-os-mcp-tools-inference` (the coordinator's run `native-17-mcp`): 53 passed, 1 failed (`a_long_run_answers_with_a_job_handle_that_reads_and_cancels`, left 0, right 1). The other three `inference_on_demand` tests passed with the schema fix below.
- Cause of the failure: not timing. `MockArtifactChannel::exchange` returned from a blocked inference without logging the command, so `frame_log` was empty. Fixed in the mock; not run since.
- `semio-os-channel`, `semio-os-run-base`, `semio-os-store-tests-04`, `semio-os-store-durable-group-tests`: no test has run. Every later run ended before testing (a compile error in `semio-os-run`, which is not mine, the memory guard, or the disk limit; round 22 stopped with 5940 MB free).
- `native-21-check.log` (`check`, tests included) reports no error for `semio-os-mcp-tools-inference`, `semio-os-channel`, `semio-os-run-base` or `semio-os-store-durable-group-tests` (without its `durable-group-testing` feature). It does not show whether `semio-os-store-tests-04` was checked.

Fixed:
- The `schema` resource answers a declared plugin binding before an open probe. Before, `inference_on_demand` documents read as `os.agent.probe/v1` and no service was found. The inference lookup is unchanged.
- The durable-group unit laws had never compiled with `durable-group-testing`: `SharedUtf8::admit` had a new signature and `String` was no longer a mutation type. `helperCases` in `durable-group/🧪️tests/🧫️fixtures/🔣️.json` now holds `DemoMutation` values. Not compiled since.

Files: `MCP/🏠️workspace/🪪️headless-workspace-state/🦀️.rs`, `MCP/🔀️dispatch/🔌️channel-port/🦀️.rs`, the durable-group unit root `🦀️.rs` and fixture.

Still to run: `-p semio-os-mcp-tools-inference -p semio-os-channel -p semio-os-run-base -p semio-os-store-tests-04 -p semio-os-store-durable-group-tests --features semio-os-store-durable-group-tests/durable-group-testing`

## Round 10: TypeScript side (no Cargo builds)

`OS/` = `🧰️framework/🛍️products/💻️os/🔨️modules/`; `E/` = `OS/📺️renderer/🧑‍🎨engine/🧱️elements/`.

### Typecheck
`node node_modules/typescript/bin/tsc -p <T>/🗑️generated/E/tsconfig.json` (ShellHost and wgpu plugin bridge, B's command): 27 errors before, 0 after. `tsconfig.tests.json` (plus agent-shell-state and AgentBridge tests): 0.

Fixed:
- `E/🏛️ShellHost/🪞️agent-shell-state/`: wrong imports (`PanelDock` for the nonexistent `DockState`, spawned workspace store path); sync status was read as `status.kind`, which the backbone status lacks, so every document reported `clean`. New `agentSyncStatusV1` with fixture `🧪️tests/🧫️fixtures/🔣️.json`; notice kind `success` maps to `info`.
- `🧰️framework/📦️packages/🟦️typescript/`: barrels now export `PersistedAnchor`, `DockSkeleton`, `DockTab`.
- `E/🏛️ShellHost/📬️artifact-opening/🟦️.ts`: `dispatchResolveConflict` was not passed on, so the agent's resolve-conflict command had no function to call.
- `E/🔌️PluginRuntime/📥️invocation-frames/🟦️.ts`: capacity fault lacked `scope`.
- `🔨️modules/🌐️browser-bundle/🎯️action-handoff/`: removed `commit_witness` (no such field in `AppCommand::Command`); digest input is now an `ArrayBuffer`-backed copy.
- `🔨️modules/🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts`: added `InputProps.completion` BY HAND. This mirror dates from Dec 17 and was not regenerated; regenerate it with Cargo in a central round and compare.

### Vitest (repo's `node_modules/vitest`, Node, renderer config, explicit `SEMIO_VITEST_POLICY`; script `<T>/🗑️generated/E/vt.sh`)
- AgentBridge suites (`SEMIO_INCLUDE_AGENT_BRIDGE=1`): 5 files, 105 pass.
- plugin-runtime suite, framework plugin runtime, agent-shell-state, agent-dialog-open: 5 files, 273 pass.
- `repo run @semio-tech/framework-renderer-react:agent-bridge-check` was stopped after more than 7 minutes in `graph.host.plan` (project graph inventory); the suites were run directly instead.

### Bun tests near the changed code
- agent-artifact-route 41 pass; revision, secondary, original-media effect owner pass.
- `OS/🏪️store/👷️worker/🧩️actor-wire-helpers/🧪️tests/🧪️revision-refusal.test.ts`: stale stub (no `claimedDownloads`), fixed, 2 pass.
- NOT fixed: `OS/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🧪️tests/🟦️.test.ts`, "worker emits witness metadata only for the exact negotiated child" (8 pass, 1 fail). `../🟦️.ts:144` throws `action-witness-unavailable` for every `commitWitness` request, also in HEAD: the witness path is unfinished work outside this ticket.

## Round 11 (no Cargo builds)

### Commit witness admission (TypeScript; tests run, typecheck 0 errors)
- `🎯️action-dispatch/🟦️.ts`: custody is reserved in issue order before the command queues, the lease negotiation is checked again on the turn lane, command pages carry metadata bit 1, the operation start is bound on success and failure, and a cancelled or failed command retires its custody.
- `📥️commit-witness/🟦️.ts`: `discard` drops custody of a command the guest explicitly refused (it would otherwise stay until session close).
- `🎭️actor/📮️shard-client/📜️wire/🟦️.ts`: `commitWitness` page option.
- action-dispatch suite 9/9 (including "emits witness metadata"); all other commit-witness, turn-effects and wire-helper suites pass.
- (Superseded by round 12.) NOT end to end: the Rust guest still refuses witness metadata (`COMMAND_COMMIT_WITNESS_NEGOTIATED=false`, `🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs:12`, asserted by its unit test). The TypeScript lease negotiates on app channel 26, so a witness request now reaches a guest that refuses it, which ends in actor recovery. Opening the Rust gate needs a build and the signed pointer journey.
- Unrelated, not fixed: `📥️original-replay.test.ts` 0/2; it calls `crossOriginalMedia`/`openOriginalMedia`, which `ReservationActionDispatch` does not have.

### Cancellation and progress inside `store_from_pair` (Rust, NOT COMPILED, NOT RUN)
- `decode_history_observed` (per record), `parse_decoded_document_spr_observed` (per edit), `settle_parsed_envelope_observed` (replay in slices of 64 operations); stages `PairStage::{History, Edits, Replay, Seeding}`. `store_from_pair` takes `observe: &mut impl FnMut(PairProgress) -> ControlFlow<()>`; GIS inference, the two bin-04 callers and the durable-group recovery law are updated; the genesis pack is now decoded after the edits so that a cancel never drops a bare projection.
- Test `opening_a_pair_reports_every_stage_and_cancels_inside_each`, fixture `🔣️pair-progress.json`.
- Still not interruptible: the recovery pre-scan of the history, history projection and validation, and seeding the live replica.

### Late replacement notice to the agent (React shell done; Rust NOT COMPILED)
- The guard tells a run once when it is held after its caller already heard the final outcome; the React route then sends `state {lateReplacement: {txnId}}` with reply id 0 (no wire change).
- The gateway keeps it per connection and hands it out once as `notices` on `semio://ui/agent-messages`, with a resource-updated event.
- Shared case `🌉️mcp/🧵️bridge/🧪️tests/🧫️fixtures/📣️late-replacement.json`: route test (passes) and UI resource test (not run).
- Headless and wgpu: nothing added; see the checked evidence in round 12 (the earlier "no late case in wgpu" was wrong).
- `store_from_pair` signature was left mixed with its old form on disk (replica merge, nothing in `.cache/f/lost`); repaired, and the changed Rust files pass `rustc -Zparse-crate-root-only`.
- Vitest: route, guard and AgentBridge suites 105/105, bun route and guard 52/52. tsc: only errors in `World3dHost` (missing `📐️working-plane`) and `surface-scene-lanes`, not from this work.

## Round 12 (no Cargo builds)

### Witness admission follows a guest declaration
- Why the gate stays closed: `COMMAND_COMMIT_WITNESS_NEGOTIATED=false` with its two siblings (window selection, picker). The LAYOUT-PLUGIN-END-TO-END notes record that compile and mounted validation of the guest path are pending (`LAYOUT-PROGRESS-2026-12-13.md`, `SIGNED-DRAWING-FLAG-CHAIN-20261213.md`); `git log -S` shows only one snapshot commit (a4148354808d), so history says nothing more. Without a build the guest path cannot be shown complete, so it was not opened.
- New: descriptor member `commitWitnessVersion` (registry schema, `PackageDescriptor::commit_witness_version`), filled from `GUEST_COMMIT_WITNESS_VERSION: Option<u16> = None`, which also defines the reactor gate, so declaration and gate cannot differ. The host admits a witness only on channel 26 AND with declaration 1 (`commitWitnessAdmittedV1`), else refuses before reserving or invoking with `action-witness-unavailable: <EN> — <DE>`.
- Opening it later: set the constant to `Some(1)`, then build and run the signed pointer journey.
- Shared fixture `execution-lease/🧪️tests/commit-witness-capability.json` (TS test passes, Rust assertion not run). "emits witness metadata" now runs against a declaring guest. 85/85 bun tests (lease, action dispatch, commit witness, turn effects).
- Rust: parse-checked only, including six `PackageDescriptor` literals (two in hub; the stdio-bundle testkit one also lacked both receipt lists).
- Still open: `📥️original-replay.test.ts` 0/2 (`crossOriginalMedia`/`openOriginalMedia` missing although `request-service-operation/🟦️.ts:132` calls the former); it belongs to original media, not to the witness.

### Late replacement: checked evidence (paths under `🧰️framework/🛍️products/💻️os/🔨️modules/`)
- Headless has no late case: a replacement exists only as preview output (`🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🦀️.rs:413-434`), is loaded by `ReplaceDocument` (449-453), and commit returns only txn and edit id with `follow_up: false` (471-474).
- wgpu is NOT covered. Approval is checked only before dispatch, from the preview or the destructive flag (`…/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚰️frame-pumps/🌉️agent-artifact-route/🦀️.rs:247-248`). `LoadDocument` effects are then queued and loaded with no approval or cause check (`…/📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs:204-226`). So a replacement that the preview did not announce, early or late, is applied unapproved; the agent hears of it only if it is already in the dispatch result (`followUp`, lines 253-259). wgpu needs a guard like React's `🚧️agent-replacement-guard`; not built here.

### TypeScript errors in `World3dHost` and `surface-scene-lanes`: left alone
Another worker is moving those files now (modified 15:11-15:19 on 12-22; `📐️working-plane` and `surface-scene-lanes/🧊️content` imports changed), so the errors are mid-move.


## Round 13: raster and shooting compile errors, two conflict merges

- Conflicts (raster `🖥️app`, shooting `🕹️play-app`): written; the other machine's version already carried both sides' behaviour, only the trailing `declared_action_law` test module was missing on disk.
- Raster: retirement bounds, mutation candidate, inverse, inspection panel and test literals follow the `RasterBlendMode` enum (heap accounting counts id and name only).
- Pixels: `CompositeJob`/`RasterStackJob` gained `banded`, `band`, `next_band` (one tile row of canvas); fixture `🎞️bands.json` added. TypeScript layer tests with the libvips oracle: 13/13.
- Shooting: the sun-intensity test crate re-exports `ShootingLayerMapping`.
- Not verified: no Cargo build or Rust test ran; changed Rust files are parse-checked only; crates downstream of the failed ones were reviewed by search, not compiled.

## Round 14: modules referenced but absent

- `◻️2d/📝️text/🔤️font/🔡️cff` was absent (Rust, TypeScript, tests): written from its callers and the Adobe CFF and Type 2 specifications. TypeScript: authored fixture, opentype.js comparison over two Libertinus faces and the CID-keyed Noto Sans CJK SC, font tests 17/17. Rust: parse-checked only. Accent composition by `endchar` (seac) is refused with a typed message.
- `🖱️ui/🎬️scene/🔤️text-overlay` (and `📐️Canvas2dHost/🔤️text-overlay/🟦️.tsx`) are absent and were not written: callers only re-export the names or pass `layersJson`; no schema, fixture or producer defines the layer format or behaviour.
- `🔲️pixels/🪄️materialize` arrived at 17:53.

## Lost-edit audit (outside wfc)

Repaired:
- bim editor manifest: destructive mark on `exportModel`, `exportSheets`, `exportScheduleCsv` restored (only `deleteSelection` was left).
- bim viewer `hidden.json`: union of both case sets (9 cases).
- draw editor manifest: `action_destructive("deleteSelection")` and `action_audience("dropOnLayerTree", Input)` restored.
- MCP guest-document codec: the split-crate version (own `extern crate`/`use` lines) merged back with `original_query: None`.
- ShellHost host effects: handling of the `openWindow` effect restored; without it the effect was not applied.

Left as is, because the live file is a later evolution or the other author's version: raster tests, pixels compositing, CFF, set-roof-type-of, dag host tests, mounted-owned-child driver, replica engine and the remaining `lost-changes.py` candidates.

Open: `🎬️scenes/🖼️plane/🦀️.rs` mounts `text_overlay` and its files exist since 18:38, but the scene library no longer re-exports `TextOverlay`. Not touched.

Verification: the three Rust files parse, `host-effects/🟦️.ts` passes `bun build --no-bundle`, the fixture loads as JSON. No Cargo build, no typecheck, no tests run. This updates the earlier note that the text-overlay files are absent.

## Round 53 errors outside norm, wfc and fem

All were mixtures in the build copy; no live product file changed.
- layout mutations: `🧳️retained/🏗️fields/🦀️.rs` and `🖼️frame/🔺️batch-output.rs` pinned `live`.
- raster host and editor panels: `mutation-candidate` and the `inspection` panel pinned `then` (the copy's layer model still has a string blend mode).
- forms, architect, vcs xlsx serializers (and two stdio test files): pinned `live` (`date_1904`).

Not verified by a build; dependents of these crates were not checked in round 53.

## Static check of never-compiled crates (bim, layout, raster, forms, architect, vcs)

Tools in `🗑️generated/E/`: `graph.ts` (105 never-compiled crates of the aggregate closure), `check.cjs` (agent D's checker with a build-copy root, a fixed cycle key and match exhaustiveness), `names.py` (fields and methods only the live tree declares), `manifests.ts` (path dependencies, names, features).
- No old/new mixture found in mounted code. The 11 checker findings were inspected: `fem` ones are out of scope, the bim, forms and plugin-initialization ones are checker limitations.
- Real bug fixed live and in the copy: `settle_framework_reserved_admission` called without the caller scope in the vcs and architect editor tests.
- Newer bim and raster files whose parents the copy does not mount yet lie unused in the copy (fields of the newer config and labels); they become mixtures only if their parents are pinned `live` alone.
- Not checked: argument and return types, method resolution, generics and trait bounds, visibility, borrows, macro and derive expansion, const evaluation, features.
