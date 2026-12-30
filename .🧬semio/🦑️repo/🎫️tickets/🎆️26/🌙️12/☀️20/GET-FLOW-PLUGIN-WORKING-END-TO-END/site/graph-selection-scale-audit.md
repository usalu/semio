# Graph selection scale audit

Installed Chrome run 20261227T144637811Z-94991-fevkc0 established syncFromSceneJson and selectAll succeed for 10000 nodes; selectedNodeIdsJson refuses native encoding ownership. The WASM export in NodeGraph/🦀️.rs:860 clones the complete selected Vec<String> and encodes it with a fixed 256 KiB NativeEncodeControl. Production readers in wasm-graph-surface dispatch-graph-edits and window-instance-id call it, so the failure is on a real interaction path.

The board schema DAG JSON owner exposes only whole-value encode_dag_node_ids_json(&Vec<String>, control), backed by to_json_string_controlled; it has no typed paging/streaming codec. Graph state exposes selected_node_id_refs() and selected_node_count(), while selected_node_ids() collects owned clones. Other whole copies occur in selection_domains() for nodes/edges/handles, scene rebuild selection preservation, and pending_gather.target_ids. selectionDomainsJson is optional in TypeScript but absent from the Rust GraphSession export.

A durable design needs a schema-owned bounded page or continuation API over borrowed selection state, with a mutation revision or held snapshot so pages cannot silently mix selections. Update every production consumer and interaction publication together, preserve cancellation and progress, and avoid rescanning from the beginning for each offset. Never truncate the result. A larger fixed encoder limit alone remains bounded but clones and serializes the whole selection, so it is only an explicitly scoped interim, not a responsive solution. No production edit or heavy build was made.


### Selection read authority and ordering

`NumericSet::iter` walks ascending numeric keys by rank, and `key_at_rank` already supports indexed access. The graph selection projection filters numeric keys without a matching host widget ID, so any page cursor must advance by numeric rank rather than count of emitted IDs. `selectAll` currently mutates the graph without incrementing `interaction_revision`; that revision cannot establish stable page reads without correcting all mutation paths.

`sync_from_scene_json` directly parses with `serde_json::from_str`, with no input-byte admission visible on that path. The whole selection serializer first clones `Vec<String>`, then the controlled JSON encoder allocates a `DslValue` copy and measured output under the caller’s 256 KiB authority. There is no established admitted scene-size allocation grant on this path from which to safely derive a larger encoder authority. The shared `JsonBorrowedWriteCursor` can traverse borrowed values incrementally, but returns an owned complete String and still requires output allocation authority; it alone cannot establish one. A complete repair needs a schema-owned graph/selection admission and output authority (plus a bounded page/continuation for responsive consumers); a larger arbitrary ceiling or page-only consumer would leave the existing public operation unresolved. No production files were changed in this audit.


### Browser-owned selection port

The schema and real renderer now expose `selectedNodeIds(): string[]`, replacing `selectedNodeIdsJson()`. GraphSession publishes directly into a browser-owned `js_sys::Array` from `selected_node_id_refs`; it does not allocate the full ID vector or JSON in native memory. Runtime interfaces, scene hosts, keyboard operations, diagnostics, playground stub and host fixture use the new method. Existing JSON command and DOM boundaries stringify in JavaScript. Selection domains still use their optional typed-domain JSON source when available.

Contract red: `20261227T145215104Z-10487-ois933` (new runtime method absent). Contract/Ajv model green: `20261227T145354167Z-14925-i86ih7` (2 tests, including a 10,000-ID model). This is source and model validation, not a compiled WASM or Chromium run. Actual 10,000-ID readback, order, and integration must be rerun against the rebuilt engine.


Renderer host-rendering-and-gestures suite: `20261227T145659799Z-21906-rfyct3`, five passed with 21 other cases skipped by the focused name filter. The first launch `20261227T145617942Z-20320-8q4i7g` stopped before tests because the explicit Vitest policy was missing; the successful run supplied the documented policy with one worker and ticket-local cache. Production-source search found no remaining `selectedNodeIdsJson` references; historic ticket material and the ticket-only baseline/demo retain the old name.

### Rebuilt managed Graph package, 28 December 04:02 UTC

The official release owner published WebAssembly SHA-256 `a71098f4f7d40084981c46262d4f0bced95c9f099771756da6777fade7cb691b` and the generated `selectedNodeIds()` port. Installed Chrome 159 returned every ID, in SQLite's expected order, for 200, 2,000 and 10,000 nodes, through four trials each. The 10,000-ID read took 6–7 ms, select-all 13 ms and scene sync 59.7–65.2 ms. No browser errors or failures were reported (`20261228T040213798Z-52794-hqgtrn`).
