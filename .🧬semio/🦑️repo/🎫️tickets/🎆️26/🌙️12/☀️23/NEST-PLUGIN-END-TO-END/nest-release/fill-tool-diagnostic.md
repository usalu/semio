# Mounted 3D Fill tool diagnostic

`mount-smoke.mjs --fill-tool STAGE EXPECTED_COMPONENT_SOURCE_DIGEST EXPECTED_COMPONENT_SHA256 BUILD_2D BUILD_3D NATIVE_RESULT_2D NATIVE_RESULT_3D` retains the normal candidate verification and selects only 3D. After loading Mixed Carton Pallet it opens the Tool panel, selects the `Fill Remaining` tool, opens Tool runs, and requires the `framework.toolRun.ready` group labeled `Fill Remaining` and its Start control. It does not start a fill run.

The shell constructs tool panel leaves from `resolve_mode_tools` for the active mode and selecting a leaf arms that tool. The run panel emits its ready group label from the selected registered tool. Thus the diagnostic checks the mounted mode/tool path rather than merely the static declaration.

The synthetic Chrome/Playwright self-test passes both the positive route and refusal when the Fill tool is absent. It exercises the diagnostic interaction only; a real mounted candidate has not yet been tested.
