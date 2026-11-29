# Procedural 3D React browser verification

## App entry and asset provenance

- The application entry is the Generation3d variant of the React OS prototype, `/?plugin=generation3d`. `procedural3d-play` is a retained document identity and is absent from the repo build catalogue.
- The existing 6018 listener served the previously installed 222,351,213-byte requester core. The browser acceptance run used a separate 6022 listener from `serve-generation3d-native.ts`.
- The existing install helper verified the complete fresh local requester manifest and atomically installed it into the already activated React layout. The installed aggregate digest was `93d34cde3bf7d4625fb93b3f8f1c979df3b0924dd788279944722f6dec0a9f4d`. The component predated some later engine edits, so it is an intermediate browser witness.
- The ordinary HTTP response exactly matched the built 225,252,534-byte core (SHA-256 `ef180ba2e451fe24f359c8de23289dd678d9ae97d61e9499a5fa3eef8f601f49`). Chromium fetched the versioned requester core with HTTP 200.

## Intermediate browser run

- The React editor published its five-window roster and painted the flow surface with WebGPU. Contributions included Procedural, Flow, BRep and Math, with 425,209 JSON characters. The initial `flow.extension-not-contributed` status cleared by the 31-second observation, and the preview entered `computing` without a fault.
- The selected journey rows are boot with role/mode switches and edit with undo/redo. The baseline-first assertion keeps editor changes gated on a rendered preview. Extension and contribution tracing are enabled.

- All nine requester routes in the installed manifest returned HTTP 200 and a content length matching disk. The three Wasm cores returned `application/wasm`; the generated JavaScript and JSON returned their own media types.
- Browser Math invocation began at 101.620 s, returned its 87-byte phase answer at 103.858 s, and delivered it to the requester at 104.377 s. The next observation reported 4 of 7 units, with one invocation in flight and no mesh or fault. Delivery after the answer took 519 ms and emitted zero effects while the test was switching modes. The uninterrupted run below measures the normal completion path.
- The viewer mounted by 134.069 s. Switching roles interrupts measurement of the original editor preview, so the geometry gate is also exercised on an isolated edit-only run.

- Row 1 finished at 159.468 s. Edit displayed seven graph nodes, both of its windows, and no page errors or faults. The 90-second mesh gate failed. Generate displayed its roster, form and preview. Viewer mounted on the third shortcut and painted its preview. Edit remounted on return. Generate and Viewer checks passed. I ended the combined run after this row persisted so the next run could observe the editor without mode or role changes.

## Edit-only geometry witness

The separate diagnostic Playwright run selects row 4, checks the same component digest before navigation, and observes the editor for up to 600 seconds before attempting the edit. The browser exposes loopback DevTools on port 9338 for an independent worker profile while the engine rebuild continues.

- The first Math invocation began at 90.725 s. It answered with 87 bytes at 92.348 s and was delivered with one follow-up effect at 102.664 s. At 151.008 s the Edit preview was still computing at 4 of 7 units with one request in flight, no drawn geometry and no reported fault. The probe’s diagnostics filter already discarded both silent-unit markers before those lines could reach Playwright, so their absence in this run does not measure guest behavior.

## Diagnostic filter correction

The opt-in diagnostic bridge and page handler now use the same filter. It retains `typed-operation silent units=` and `typed-operation … advanced … units with no change` alongside existing cleanup diagnostics. A Node syntax check passed. Four cases covered both typed-operation markers, an existing cleanup diagnostic, and a routine progress line that stays filtered.

- The diagnostic run loaded the real Math and BRep extension modules and reached the fifth invocation at 255.934 s, with two requests pending. It held at 4 of 7 units and zero geometry. The worker profile attributed approximately 20.26 s inclusive of a 50 s sample to WASI write, flush and write checks, and about 2.86 s to clock imports. The old binary prints repeated semantic UI-copy and alias debugging that no longer exists in the current Rust source. I stopped the instrumented run at approximately 273 s and started a clean edit-only witness on the same verified digest without the native diagnostics flag.

## Box Shell capability cancellation attribution

- The independent capability harness serves a blank page and invokes the installed BRep actor directly. Its tessellation call supplies a progress handler and no abort signal. The normal browser driver would report `extension.request-cancelled` for a caller abort or `extension.request-unanswered` for exhausted turns. This run received and decoded the BRep guest’s own `tessellation invocation cancelled` fault after both authored operators had completed. The HTTP host only supplied extension bytes.
- Box Shell in isolation produced 120 triangles and 120 segments with bounds from [0, 0, 0] to [2, 2, 2]. Its earlier failure followed successful tessellations on the same BRep request actor. The actor bridge reuses an original operation/generation across inbound request IDs. The session’s completed cancellation marker is keyed by those values, a borrowed handle address, length and tolerance. Reusing that address in a later request can alias the completed request’s marker.
- A separate source edge can mark a completed tessellation row retired before checking whether the new mesh fits the retained grant, then return `awaiting-grant` and encounter `Cancelled` on retry. The current browser bridge passes a 2 GiB operation grant for copy and capacity and caps fuel independently. This edge is unlikely to explain the small Box Shell mesh’s sequence-dependent failure.

## Clean intermediate browser replay

The second edit-only run used the same verified 20:18 requester and normal guest diagnostics settings. It delivered six Math/BRep extension responses in 9.25–13.35 s per response, and the last DOM observation at 361.008 s still reported 4 of 7 units, two pending, no app fault and no drawn geometry. Playwright returned `Browser closed` at 662.751 s during the pre-edit geometry wait. The requester provenance and page error rows passed. The run never reached edit, undo or redo.

## Tessellation grant fix

The planar cursor can explicitly decline unsupported geometry and return control to the Session’s synchronous fallback. The fallback formerly marked the row retired on native completion, allocated and cached a converted mesh, then compared its actual buffer size with the retained output grant. A short grant could lose the only output and turn the next retry into a cancellation. It now keeps the completed native transfer in the original row, quotes the prospective converted buffer extent and waits free of mutations and allocations on short grants. It converts and publishes when the grant covers the quote. Numeric buffer allocation and quoting account for pick IDs and appended vertices, and no intermediate f64 triangle mesh is needed in the conversion.

The shared fixture describes a tetrahedron, its bounds, indices, volume and 144-byte numeric output. The Rust law checks a funded Session row holding that completed transfer through zero copy/capacity, one byte short on each axis, and exactly enough funding. Both source and retained quote remain identical after denied turns. The independent Three.js oracle and the other three schema/session checks passed through `repo test-file`. The native filtered run is queued behind the active component builds.

## Session source split

The Session crate now delegates JSON parsing and native BRep command dispatch to `semio-s-spatial-kernel-semio-invoke`. Session still parses before acquiring the kernel lock, handles dispose and retain under its claims lock, and adds newly returned geometry handles to its original authority. It reexports the same invocation error. The NativeMeshExport state machine moved to `semio-s-spatial-kernel-semio-mesh-export`, with the Session methods keeping their original authority checks and public result types.

The repository’s own source reader measured 210,807 bytes for the Session’s production closure and 271,147 bytes with its internal tests, after the operator registration split and before the separate test-target moves completed. Both new crate manifests and the Session dependency paths resolve. The workspace lock update belongs to the coordinated split.

## Current geometry law entry points

The Session unit tests and public lifecycle/mesh integrations now drive the geometry port through original work and effect-shaped close turns. The one-fuel capture-close law keeps its separate direct effect and source receipt, including zero grant and cancellation observations. The public mesh transport law compares real sphere tessellations with their JSON representation. The finer-tolerance cache assertions now run on the original fallback transfer that publishes the cache. Session claims and call lifetime tests use explicit begin-retain, funded retain/close steps, and request-specific cancellation.

The neutral tessellation fixture separates the source lifetime grant and fuel from the original per-turn policy. Its private native test and standalone released-source case both use that split, so source birth can be paid without widening the business turns.

## Managed React acceptance

I started the product serve via `repo run @semio-tech/framework-os-dev:serve-generation3d-react-prototype --exclude-dependencies` with `S_OS_PORT=6023` and `S_LOCAL_ONLY=1`. The command completed graph target selection after restarts caused by concurrent workspace changes, obtained its host reservation, and reached tool bootstrap. The managed port returned the editor HTML with HTTP 200 and the 225,252,534-byte intermediate core with `application/wasm` and SHA-256 `ef180ba2e451fe24f359c8de23289dd678d9ae97d61e9499a5fa3eef8f601f49`. I stopped only my managed serve after its 3,531 MB reserve appeared in the BRep build’s capacity wait. Port 6022 continued returning HTTP 200. The latest requester build had not published a replacement core yet, and the managed browser journey remains pending.

## Optional shell checks

The picker, localization and keyboard probe verified the mounted requester digest. The host capacity warden suspended its browser before navigation. I stopped that browser and its probe to return memory to the component builds. The editor host on port 6022 remains available. This run made no shell assertions.

## Tessellation output custody audit

The native fallback quoted one mesh and allocated a second copy for the cache, plus the cache key, cache backing and pick labels. Publication now quotes the reserved cache slot separately, then pays for a single exact converted mesh, the component directory, the complete UTF-8 pick labels and one cache key. The cache takes the original native transfer without another mesh conversion. An explicit cache read converts that transfer on demand and keeps the existing tolerance and revision checks.

The shared tetrahedron fixture now carries a full face label. Three.js independently verifies the hull bounds, triangle count, volume, numeric output width and the label’s UTF-8 byte count. The native law checks exact heap growth against receipts on cache reservation and funded publication, three short grants with no heap change, and pointer identity of the original transfer in the cache. Native verification is pending behind the active pinned-toolchain build.

Session originally debited the same event twice when its allocation effect reported performed work and its tessellation or cancellation port reported the work in the result. Settlement now charges the greater observed count once. This keeps unmetered legacy events accountable and allows a one-fuel turn to complete a funded publication. The source reader reports 209,261 production bytes and 260,759 with unit tests, under the 262,144-byte limit.

## Isolated mounted component evidence

The ticket Vite host supports a separate requester runtime and a separate BRep package at the editor’s ordinary asset URLs. It serves the BRep JavaScript unchanged and routes its relative Preview2 imports to the installed product vendor middleware. The middleware check verified the BRep Wasm HTTP type and length, and preservation of the vendor URL query. The journey streams SHA-256 from each selected core before Chromium launches and checks that Chromium downloaded each selected URL. The existing React host on 6022 continues to serve its intermediate artifacts.

The first and second native Session test builds found retirement API drift and a crate visibility mismatch. Controlled owners now receive the quoted copy bound and funded effect. The source-private Session port type has the same crate-internal visibility as its existing constructor. A warm combined retry with unit, capture-close, mesh and lifetime laws is queued behind the BRep lifecycle run.

The isolated host started on 6024 before either package was available. Once BRep published its native evidence file, the next asset request loaded the new package without a restart. HTTP streamed SHA-256 matched all three cores, the generated JavaScript, descriptor, manifest and bridge. The primary served Wasm is 73,899,720 bytes with SHA-256 `942565f2a2da069240c8f6b8d03d837c2551be1cf5707112e678b347ba49e726`. The host shim also matched its staged bytes, and all four Preview2 imports returned the same bytes as the ordinary product vendor routes. This BRep evidence lists 20 compiler inputs without SHA-256 witnesses and one conflicting input, so it carries no canonical component receipt. The mounted application journey still needs the rebuilt requester.

## Native Session verification

The pinned prototype run passed all eight Session unit laws, all five public Session lifetime laws and the cold mesh validation law. The fallback publication law measured the exact cache reservation and output allocation, refused three short grants without heap change, and kept the original transfer pointer in the cache. The planar physical-custody law and original validation frontier law also passed after they observed the actual retained job state.

The sphere transport fixture now publishes the same certified sphere constructor used by the mounted BRep operator. The older synchronous constructor creates a sphere without the preview-label proof and triggered a curved-shell validation refusal before encoding. The certified sphere reached transport and produced 5,069 binary bytes versus 9,610 compact JSON bytes at coarse LOD. The existing empirical half-size assertion failed by 264 bytes. A focused replay will collect all three LODs and check each complete round trip. The standalone capture-close regression remains with the geometry owner.

## File inventory for ticket close

### Production and fixture schema

- `✏️s/Cargo.toml`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧠️session-core/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧊️tessellation/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧭️admission/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/♻️retention/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🌉️generic-invoke/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🌉️generic-invoke/⚠️errors/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🌉️generic-invoke/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📤️mesh-export/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📤️mesh-export/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧬️schema/⏱️tessellation/🎟️owners.json`
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🦀️.rs`
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/📦️mesh-io/🦀️.rs`

The invocation error source moved from `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/⚠️errors/🦀️.rs` to the new invocation package. The engine owner synchronized the 19 lock owners for the coordinated Session package split.

### Native and language-neutral tests

- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧪️tests/🛂️physical-custody/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧪️tests/⏱️tessellation/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧪️tests/⏱️tessellation/🟦️.ts`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧪️tests/🧫️fixtures/⏱️tessellation/🎟️owners.json`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧪️tests/🧰️support/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧪️tests/🎒️mesh-session/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧪️tests/🏷️session-lifetime/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧪️tests/🧹️capture-close/🦀️.rs`
- `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧪️tests/♻️tessellation-lifetime/🦀️.rs`

The geometry owner took over capture-close verification and additional source-lifetime changes after the initial fixture repairs.

### Ticket verification inputs

- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/play.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/react-journey-probe.mjs`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/installed-procedural-vite.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/serve-generation3d-native.ts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/test-installed-procedural-vite.ts`

## Fresh requester mounted replay

The pinned build produced a canonical requester receipt with source-tree digest `cf81ff6cd331f0bd7fbddfa6693d116f9459e78e46029ba157cf899f255f7d84`. The isolated 6024 editor served and Chromium downloaded its 225,286,561-byte core with SHA-256 `8b03025df5a13b478c1a6ced0fc59ffdd988eec33b08f6f4557fa1f9fe094b3b`. Chromium also downloaded the verified first native BRep candidate. The clean run used the normal Math and Flow packages, one V8 compilation task, ordinary module URLs and no Playwright route instrumentation or native diagnostics.

The initial extension-contribution fault cleared by 31.4 s. The preview reached 4 of 7 units by 106.5 s and the BRep core downloaded by 211.5 s. The preview stayed at 4 of 7 units with zero geometry through the 600-second baseline window. At the row result it reported one in-flight contribution and no fault. Both core checks and the page-error check passed. The browser screenshot shows the real graph and a running evaluation with an empty preview. Edit, undo and redo did not start. The clean result is under `🗑️generated/journey/native-requester-fresh-edit` while this ticket is active.

A second replay keeps those two verified packages, exposes loopback DevTools port 9338 and records contribution timing. Native diagnostic emission is off. An OS renderer sample from the first run found one dedicated worker active in unsymbolized JIT stacks near the baseline stall, so the DevTools profile can identify its active frame.

## Repeated Math admission in the mounted editor

The clean extended Chromium replay made a fresh `math.vector` request for `extrusion-axis` with hash `17647890481751977919` and Z 6. Requests 2 and 4 resumed this exact job with 4,096 units. Request 4 returned a completed reply at 300.467 s with 2,689 of 2,689 units. The requester finished delivering it at 430.601 s. The BRep profile resumed under a separate hash, then request 6 at 521.408 s readmitted the same Math node with the original full input and dependencies. The BRep profile independently completed and replayed. The trace observer now serializes UInt64 pack fields as strings and a read-only DevTools collector recovered answer phases from the active run.

The reply receiver wrote completed dictionaries into the Session neural cache. Each mounted tick created a new host with a different empty cache. The shared host constructor now takes a snapshot and leases the Session cache during construction. The procedural 2D editor, procedural 3D editor and Flow editor use that constructor. The protocol law uses the captured 289-byte completion for Z 6 and checks that the next host sees the decoded result under the exact request hash after retiring the preceding host. The focused native law is queued on the pinned repository profile while another test owns the build directory.

### Additional changed files

- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🚦️eval-status/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation/🧪️tests/🔁️math-resume.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation/🧪️tests/🧫️fixtures/🔁️math.json`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs`
- `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️host/🦀️.rs`
- `run-native-session-tests.py`
- `replay-math-completion-law.py`
- `recorded-math-completion.test.ts`

The extended replay ended after 18 minutes and 35 seconds once both completed node hashes had been admitted again. It finished at 4 of 7 units and zero meshes with both selected core checks and the page-error check passing. Its exact 289-byte Math result independently decoded as vector [0, 0, 6] with 2,689 completed units using the existing browser pack implementation.

The 6024 host now discovers staged Math and Flow on their ordinary URLs. It serves the first BRep candidate until the preferred package has both component receipts and the final compiler evidence marker. The middleware test covers late discovery and automatic promotion. The restarted host streamed all seven fallback BRep files with matching lengths and SHA-256. The original 6022 host remains available.

The ticket Three.js test independently constructed the captured reply vector from the request’s Z input. It passed all five assertions, including the decoded completion flags and unit counts. The lock-free native replay exposed reused compiler artifact filenames with inconsistent metadata identities. The pinned Cargo target will rebuild the dependency closure.

## Mounted locale and accessibility

The ordinary React host on 6022 passed English to German to English switching, translated panel tab names, keyboard focus in both editor windows and the Generate/Edit mode chords. Chromium reported zero unnamed classified interactive nodes and no page errors. The separate status row found the focusable World3d host itself lacked an accessible name and role. The view now exposes a named group using the existing typed translation schema and the shell’s selected locale. The shared fixture asserts the named keyboard target and the live status within it for English and German.

- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📚️I18n/🟦️.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/⏳️compute-locale.json`

The post-fix 6022 Chromium replay passed both rows and the page-error check in 34.5 seconds. The focused World3d component tests passed the explicit language and unnamed-without-locale cases. The jsdom canvas reported its usual missing WebGL context diagnostic.

The browser journey now accepts the selected Flow core digest alongside requester, Math and BRep digests. The ticket Vite law also verifies that a newly installed requester inventory becomes visible to an already-running host.

The ordinary 6022 camera and inspector row passed. Alt-right drag changed the camera position, wheel zoom changed the target distance, and both left the graph viewport unchanged. Selecting Column Height in the artifact tree selected graph node `height` and exposed inspector value 6, matching the authored document. The separate example-picker row switched Hexagonal Mushroom Column to Rectangle Wire Preview and replaced both model and rendered widget IDs with `height`, `rect`, and `width`. Both runs passed the page-error check before the rebuilt geometry components were available.

The shared cache fix has separate coverage from true operator replacement. The current Flow registry reset changes generation and retires the baseline and progress ledger. Its existing reset owner lacks the Session-owned neural cache, whose node keys include the kind and typed inputs. A focused hot replacement check is still required before treating that case as verified.

## Older mounted document history

The intermediate 6022 package committed height 6 → 8. Undo still showed 8 after 45 seconds. The native bridge reported `plugin.completed.decode` while refreshing typed completion and processing preview cancellation. Redo did not start. The first traced rerun encountered a separate React boot error when the command bar received `resolveSyncTargetSession` but failed to read it from its parameter object. The command hook now receives the resolver that its caller already passes. The served JS contains the corrected binding.

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx`

## Cancellation replies and actor routing

An exact browser trace identified native completion refusal on two pre-fix BRep payloads. `evaluateCancel` returned the 39-byte JSON object `{"ok":true,"retired":0,"pending":false}` and `tessellateCancel` returned the 23-byte object `{"ok":true,"retired":0}`. The browser completion path requires intrinsic Pack. A separate direct Chromium request proved the old `as_f64` projection missed an adjacent UInt64 job key. The shared SDK now writes canonical Pack for BRep and Math, validates exact paired target fields, preserves intentional cancel-all, and advances bounded evaluation retirement. The 64-byte acknowledgement grant covers the actual Vec capacity, including the 41-byte evaluation reply at the largest representable retired count. A 27-assertion Bun/Ajv check agrees with the native fixture at the UInt64 boundaries.

The diagnostic 6022 replay replaced only the two exact previously captured JSON byte strings. Three recorded replacements decoded without the prior refusal. The gesture committed 6 → 8 and the short observation still showed 8 after Undo. The longer root replay captured the history reply setting canRedo=true, then the authored value restoring to 6. That separates a delayed old projection from the cancellation reply decoding refusal. The unmodified browser run remains the acceptance gate.

Generation3D now records Math evaluations, BRep evaluations and BRep tessellation independently as the editor or viewer emits them. The run carries those markers through an interruption while preserving the existing session-level release and attached-window address. It emits only the capabilities whose work it emitted. Each pending reply repeats the original request’s actor correlation and has to match a currently contributed cancellation actor. Missing contributions are skipped independently. The eight language-neutral cases cover both actors, single BRep capabilities, each missing contribution, pending retries and a run cancelled before dispatching any extension. The independent Bun/Ajv replay passed all 24 assertions. Rustfmt parsed all nine affected Rust files. The Rust test and mounted acceptance still need the new linked requester and extension packages.

### Cancellation source and tests

- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/🛑️cancellation-invoke/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/🛑️cancellation-invoke/🧪️tests/🧫️fixtures/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/🧩️extension-resources-topic-and-command/🦀️.rs`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🦀️.rs`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/🔬️extension-guest-standalone/🦀️.rs`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/🦀️.rs`
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/🧪️tests/🔬️unit/⏱️retained.rs`

The following files are under `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any`.

- `🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs`
- `🧵️preview-eval/⏯️tool-run/🦀️.rs`
- `🧵️preview-eval/🪟️window-addressing/🦀️.rs`
- `🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/🛠️preview-and-flow-eval-window-command-work/🦀️.rs`
- `✏️editor/🪟️artifact-editor-impl/🦀️.rs`
- `✏️editor/🧪️tests/🔬️unit/🦀️.rs`
- `👁️viewer/🌐️flow-eval-chain-and-bounded-job-factory/🦀️.rs`
- `👁️viewer/🔭️viewer-and-interaction-topology/🦀️.rs`
- `🧪️tests/🧫️fixtures/🛑️preview-cancel.json`

Ticket tests `recorded-cancellation-pack.test.ts` and `preview-release-routing.test.ts` verify the canonical acknowledgements and actor routing independently.
