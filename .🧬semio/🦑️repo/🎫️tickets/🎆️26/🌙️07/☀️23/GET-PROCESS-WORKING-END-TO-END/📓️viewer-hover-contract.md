# Viewer Hover Action Contract

The Process3D Viewer owns `NoConfig`, `NoTransient`, and a no-op command; its workpiece renders every instance with `hovered: false`. Declaring `setHover` without implementing a state owner would only silence the diagnostic and would not implement hover.

The generic World3d renderer publishes `setHover` on any instance without an interaction domain. It also publishes `worldPick` on a click and `worldSelect` for marquee gestures. The Viewer declares none of these. `disabled` disables mesh picking but renders it in the muted disabled style. `componentPickable: false` plus an exclusive empty selection target set stops mesh picking and padded hits, but does not suppress empty-click or marquee dispatch.

A complete fix needs an explicit non-interactive World3d scene contract honored by the renderer for hover, picks, and marquee, while preserving local camera control and normal mesh appearance. The alternative is to implement and declare genuine ephemeral Viewer hover and selection owners. Either approach needs mounted renderer coverage. The former leaves the Viewer action descriptor and its Pack/AST expectation unchanged.

## Implemented

The Viewer now emits `selectionJson` with `interactive: false`. World3d suppresses its surface action dispatch, mesh picking, pointer-driven marquee and missed-pick handling for that scene. Camera changes remain local. The Viewer manifest has no new actions, so its descriptor Pack/AST does not change. Fresh-source Vite gates pick up renderer changes directly; Process Viewer WASI must be rebuilt.

The mounted component test exercises hover, click, marquee and local camera movement from a JSON fixture. Its first execution was stopped by the host memory warden without a capacity grant; an admitted run is queued.

## Verification Follow-up

The original ungranted Vitest process was terminated by the memory warden. The later queued tool session `13064` no longer exists in the tool runtime and no terminal result was retained. A live process and scheduler check found no matching Vitest process. The original ad-hoc invocation omitted the renderer configuration and cannot establish the intended suite even if it had run.

The renderer configuration is `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`. It includes the World3dHost component suite only outside `fundamental` and `quick`; set `SEMIO_TEST_LEVEL=long`, specify this config, filter the component suite path, and use `-t keeps passive scenes` under a `repo capacity run` reservation.

The native law `render_world_scene_contains_processed_mesh` is in the Viewer library test module and parses `selectionJson` through `serde_json` to assert `interactive` is false. The adjacent `definition_declares_the_world3d_surface_and_body_key` checks the action list remains empty. Live `repo cargo ... test -p semio-s-artifact-process-process3d-viewer --lib --test mounted-copy-archive` invocations were observed (parent PIDs 39170 and 56719); these already select the library laws and should not be duplicated. No test verdict has been established here.

## Mounted Viewer Input Evidence

The Firefox Viewer scenario now projects an exposed triangle of the processed mesh using the camera and geometry lanes, then drives trusted hover, primary click and drag. Captured trusted events must reach the intended mesh coordinates; selection and exact geometry payloads must remain unchanged, and no dropped-action diagnostics may appear. A trusted middle-button drag must reach its intended endpoints and move the local viewport camera by a measurable amount. The subsequent Editor return compares the full recorded steps and rows exactly. The native Viewer library law checks the passive scene flag because public DOM selection diagnostics omit that flag.

`process-actions-viewer.test.ts` validates scenario ordering, JavaScript syntax, input channels and preservation assertions. Its focused Bun run passed: one test, 46 assertions. No browser run was performed for this edit.
