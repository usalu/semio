# Source bounded serialization review

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🦀️.rs:287` preflights buffers, node names, and image/buffer URIs only. Large `document.extras` or other unchecked fields pass this check. `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧾️payload-wire/🦀️.rs` then calls `snapshot.to_value()` and converts the entire resulting tree into JSON before `to_string_pretty_bounded` enforces its byte limit. Opening or applying Source can therefore allocate and copy the entire oversized tree and block, despite the bounded output. The size check must cover conversion itself, for example through a bounded streaming serializer.

The reviewed direct BIN length helper has no additional concrete finding from this static audit. Native compilation and execution were not run.

## Borrowed projection trace

`🧬️schema/📸️snapshot/🌱️value/🧵️canonical/🦀️.rs` implements `ArtifactCanonicalJsonTree` for `GltfDocument`, with hand-authored field order and presence predicates; its `GltfJson` implementation preserves object entry order and represents numbers as floats. It is a borrowed seam for the document subtree. The snapshot wrapper still needs its own projection for `schema`, `document`, `buffers`, and `sourceForm`, including the exact `Vec<Vec<u8>>` representation from `ToValue`. The existing canonical tree cursor emits compact JSON, whereas Source requires the existing two-space pretty layout. A bounded pretty sink must reproduce escaping and float spelling as well as field presence. Existing camera and primitive tests compare parsed JSON, so they do not prove byte-exact field order or number spelling for Source. `🚪️io/🧵️json-source` is compiled only under `#[cfg(test)]` and supplies subtree and asset examples, not a complete document or snapshot projection.

## Controlled conversion follow-up

`🧬️schema/📸️snapshot/📷️cameras/🦀️.rs:122` implements only `ToValue::to_value` for `GltfCamera`. The default `to_value_controlled` returns `UnsupportedOwner`, so any snapshot with a camera fails bounded Source conversion and is reported as too large. `GltfCameraProjection` at line 81 also lacks a controlled implementation; a correct camera implementation must preserve its flattened discriminator and fields. Other inspected custom field codecs declare controlled counterparts; no additional concrete mismatch was established in this static review.

Further snapshot-field sweep found controlled counterparts for `GltfMorphTarget`, ordered attribute maps, `present_json`, and `GltfJson`; remaining snapshot records and `GltfSourceForm` derive `ToValue`. No additional concrete unsupported type or structural mismatch was established.

## Preview static sweep

Inspected compressed geometry admission, scene assembly and image preview paths. No additional demonstrable defect was established without executing a reproduction. No build or native job was started.

## Host model cache import

The exact relative import in `🔌️host-ports/🟦️.tsx:1` now resolves to `🔌️host-ports/📦️model-cache/🟦️.ts`, which exports `DecodedModelCache`. The adjacent estimate import also exists. Host file creation time was 05:52:00 UTC and both cache files were created 05:56:50 UTC, consistent with an incomplete concurrent shared edit when the test encountered the missing file. The current path is correct; no test alias issue was identified. No retry was run.

## Inline download lifecycle

Static inspection found no additional concrete abort or owner-retirement defect in the inline Base64 path: each page yields, checks the combined abort and owner before decoding and after each sink write, and aborts the sink on failure; the task finishes in `finally`. Hidden-page scheduler behavior was not established from the inspected call site.

## Drawing cylinder import

`🖋️drawing/🟦️.ts:1` imports `./✂️section/🪈️cylinder/🟦️.ts`, but the section directory currently contains only `🟦️.ts`. A recursive UI TypeScript search found `analyticSectionBodies` only at the barrel import and call, with no implementation. The barrel was modified at 06:05:52 UTC; this is an incomplete live source change, not an alias issue. Its owner was not established.

## Deployed smoke action coverage

`pages-smoke.ts:1042–1083` already exercises Add box, viewport pixels, and exported mesh/node counts. It does not invoke the exposed Add Light or Add Camera commands. A high-value next deployed journey is Add perspective camera, assert exported camera and referencing scene node, then undo and redo with exported counts and camera control options. For Add point light, assert the `KHR_lights_punctual` root record and node reference through export and undo/redo; a reliable pixel test needs a known lit fixture and light placement. This is a coverage gap, not an established product defect.

## Material and viewport static review

Inspected material texture selection, coordinate validation and extension bindings; no additional concrete defect was established in this static pass.

## File delivery static pass

No additional shipped editor file-delivery defect was established. The standalone `parse_gltf_file_set` helper handles external PNG/JPEG only, but the retained editor importer follows a separate path and explicit WebP handling; no editor reproduction was established.

## Animation and viewport static pass

No additional concrete preview defect was established in the inspected animation and gizmo paths.

## Drawing source follow-up

The current drawing barrel imports `✂️section/🪈️cylinder/🟦️.ts`, which now exists along with tests. `✂️section/📐️analytic/🟦️.ts` is absent. The failed analytic import therefore reflects a transient shared edit or older snapshot; the live barrel and cylinder path agree.

## Simultaneous viewport cache

The Rust viewport assembly and lane caches each retain four entries keyed by document revision and scene (also hidden set for lanes), so alternating two committed documents does not alone evict those entries. The separate renderer rig decoder was not located in this pass; repeated decoding and an associated memory bound remain unverified.

## Rig notice caller trace

The current renderer engine source contains no production call to `worldRigRestPoseNoticeV1`; exact-symbol search found its definition and two test files only, including no WGPU caller. Its definition calls `readRigLane` directly without a scoped memo. The rig lane still retains one module-global `held` entry at `🧬️lane/🟦️.ts:217–231`. WGPU exposure and its memo ownership were not established.

## Multi-file and texture follow-up

No additional concrete defect was established in the inspected file-set admission and viewport paths. Multi-file descriptors explicitly hand off to package policy.

## Skin preview influence loss

`🚪️io/🎬️scene-assembly/🧵️body/🦀️.rs` `strongest()` discards four of eight joint influences and renormalizes the remainder. For five equal 0.2 influences, first four joints identity and fifth translated +5 on X, correct weighted displacement is +1 but the preview selects the first four and gives 0. A targeted test can decode `mesh_body_json` joints/weights and compare a rendered skinned vertex with an independent five-influence oracle. The current approximation is silent.

## Full skin influences design

Correction: [glTF 2.0 §3.7.3.3](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#skinned-mesh-attributes) permits a client to support one four-influence set, so truncation is a visible fidelity limitation, not a conformance violation. The specification allows subsequent paired `JOINTS_n`/`WEIGHTS_n` sets; preserve all pairs with matching counts, correct unsigned joint and normalized weight decoding, and weight sums across all sets.

The current Rust body flattens sets 0 and 1 to four slots. React `🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts:90–92` builds four-component Three.js attributes; `🎞️rig/🦴️pose/🟦️.ts:121–126` assumes four slots when computing joint bounds, and deformed raycasting also depends on skinning. The wire, shader/deformation, bounds, picking, and all renderer implementations must agree on any expanded representation. Standard Three.js skinning uses four attributes; arbitrary sets need a custom shader or bounded CPU deformation with explicit hardware/resource limits and diagnostics. Verify WebGL and WGPU paths separately.

Use a language-neutral five-equal-influence fixture with the fifth joint translated, a third set, normalized byte/short weights, and existing four-influence parity. Independently calculate the weighted vertex, then verify rendered position, picking and conservative bounds.

## Open/save/edit static pass

No additional high-impact, reproducible Open/Save/Undo/edit defect was established in this static pass.

## Native-to-Pages descriptor follow-up

`release-browser-descriptors-dec30.log` records a transient static-site import failure and automatic source-load retry (1 of 6), followed by continued memory-capacity waits. The current import in `browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts:7` resolves to the existing `browser-bundle/📦️distribution/🗜️packed/🔁️deferred/static-site.ts`, which exports `createStaticSiteCoreLoaderV1`. No independent current source failure was established. No build or browser-describe was started.

## Build resource audit

Read-only capacity reported 3,245 MB available, -1,247 MB calculated headroom, warden danger and 20 capacity waiters. Fleet hosts showed g1-m12 free with 7,544 MB available, but receive-only/unsealed, awake unreported and no execution report; it is not an established build-capable alternate. Other reporting execution workers were busy, refusing or stale. No trustworthy current candidate or safe alternate build route was established; the existing watcher can proceed when capacity returns. No retries or cargo jobs were launched.

## Other WebGL context resources

`WorldImageLight` rebuilds PMREM on `contextGeneration` and disposes its target on cleanup. The AO pass keeps its render-target kit per mounted scene without explicit generation handling; Three.js may lazily recreate it, so failure is unconfirmed. GLB surface clones retain loader-owned images while disposing clone textures. A targeted real `WEBGL_lose_context` test should sample a textured GLB under non-scene IBL and high-quality AO before and after restoration, verifying pixels and that shared live image backing is not disposed or needlessly reloaded.

## IBL direct validation scope

No existing context-loss/WebGL harness was found in the ticket. Static inspection shows generation-keyed PMREM cleanup and rebuild, but no real GPU loss/restore was executed; IBL restoration remains unverified.

## GLB extension texture UVs

`🧩️glb-surface/🟦️.tsx:63–76` clones and remaps UV channels only for six core texture roles. Physical-material extension maps such as `clearcoatMap` and `transmissionMap` are absent from both channel enumeration and extra shader-attribute declarations. A GLB with `KHR_materials_clearcoat.clearcoatTexture.texCoord = 2` and distinct `TEXCOORD_2` can carry the map channel but fail to install its `uv2` geometry attribute. Test by loading such a GLB, cloning the neutral surface, checking `uv2` against `texcoord_2`, and comparing rendered material to an independent loader. Include extension-map channels above 3 for shader declaration coverage.

## Retained image publication seam

`👷️file-work/🦀️.rs` `step_with_instance_owner` currently dispatches Open to package assembly while Add and Image remain permanent Pending planner stages. Open uses `SnapshotCandidate` → `SnapshotComplete` → `SnapshotPublication` and `ArtifactGenesisPublication`, a mounted replacement rather than revisioned edit events. `ImageAppendStage` and `ImageCreateStage` hold unpublished ordered mutation inputs bound to original source and destination snapshot. The required handoff is one complete ordered mutation batch into the existing retained command edit publication boundary, validating owner and base revision immediately before atomic commit and retiring unpublished owners on cancellation. Publishing append/view/image separately would expose partial state. The missing Image orchestration and retained mutation batch handoff are the concrete blocker; genesis publication is not a substitute.

## Same-owner picker supersession

React `📥️document-load-effects/🟦️.ts:471–494` natural `fileAction` branch chooses or accepts files and calls `sendNaturalFilesToActionV1` before the scoped picker logic; its `current()` checks the mounted owner, not a per-pick sequence. The later legacy branch reserves and checks a per-owner sequence at lines 498–552. WGPU has `PickSchedule` and guarded picker sequencing in `🎯️targets/🧊️wgpu/📂️shell-doc-open`, but natural-action parity needs verification. A bounded route is one per-owner monotonic pick identity reserved before chooser/drop, carried through the existing natural transfer and checked at every async read, command submission and terminal receipt; cancel and retire older transfer and only release the matching current lease. Preserve the accepted whole file set and existing limits. Test delayed A read/receipt, accept B on the same owner, release A and require only B to publish; include cancellation and independent owners. Native sequence propagation through the final accepted command remains a prerequisite to verify.

## Import abort ownership

`importAbort` is advertised in editor command rows and registered host-only. The editor reducer sends a supplied `pickSequence` to `retire_pick(instance, sequence, "abort")`; without it, `discard(instance)` removes only unscoped guest picks. `retire_pick` checks lifecycle identity before taking accumulated guest files. This cleanup does not itself cancel framework fragment staging. WGPU shell explicitly issues its separate `CANCEL_FILE_IMPORT_STAGING_ACTION_ID` control and then the guest abort. Cancellation after a partial fragment needs both owners retired; unsequenced abort intentionally cannot clear a scoped pick and must not be used to erase a newer one.

Framework `cancelFileImportStaging` requires exactly string `importRun` and `importAction`, authenticated against reservation actor, instance and action; the framework instance action route intercepts it before guest dispatch and returns `{cancelled: bool}`. `importOpenedFilesV1` currently sends `importAbort {}` on signal cancellation after submission when no pick sequence; it does not explicitly cancel unscoped fragment staging. The reservation-based abort cannot address an unscoped run. No automatic host-failure retirement was established; incomplete unscoped runs depend on restart/eviction/instance closure.

React effect dispatch resolves an undeclared command to a scoped action invocation (`ownedEffectInvocationV1`), and direct browser actor dispatch forwards it; an absent manifest definition passes the host-ingress check. Local selected-file dispatch similarly falls through to `handleAction`. The framework app builder adds both reserved staging action definitions, and the instance staging route intercepts them before guest dispatch. This is a source trace, not an executed end-to-end proof; actor, instance, registered target and exact two staging control arguments remain required.

## Browser file transport costs

Legacy `ShellHelpers/🎞️media-import/🟦️.ts:55–85` eagerly builds pages for all input strings and awaits one actor dispatch per page, plus staging controls for multi-page files. Its page size is half `GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES`; sequential actor round trips scale with the encoded payload page count. Natural `📥️document-load-effects/📚️natural-file-action/🟦️.ts:103–138` already combines admitted files into one Blob with file directory args and calls `sendNaturalSourceAction` once, with progress and abort; the signed route reaches `crossOriginalMedia`. Measure representative operation/page counts and wall time before selecting an optimization, and use the declared natural batch path only where owner, limits and cancellation are supported. Legacy chunk admission requires ordering, so dispatching its pages concurrently is unsafe. No measurement in this audit establishes the dominant cost.
