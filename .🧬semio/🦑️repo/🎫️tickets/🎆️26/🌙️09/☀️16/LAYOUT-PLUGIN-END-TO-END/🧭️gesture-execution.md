# Layout Gesture Execution

The Blueprint transform stream and abort use `streamTranslateSelection`, `streamRotateSelection`, `streamScaleSelection`, and `abortTransform` as window-local actions. The existing geometry verbs carry one-shot or commit phases as app commands. The retained factory registers separate window-transient-only action contracts and resumes the original transaction for a commit. App commands reject stream and abort phases. Host-event aborts use the local abort variant.

Layout publishes explicit gestureActions in the Canvas2d scene. React and WGPU use those routes when declared, and WGPU includes the originating window ID. The fixture also exercises a canvas without explicit routes. The guest treats each streamed pose and the final pose as cumulative, replacing its provisional leaf, and a release without a prior stream dispatches a one-shot. Shared language-neutral fixtures, the third-party transform oracle, native transaction laws, renderer corpus, and host-event assertions were updated.

Validation: the gl-matrix and lodash oracle passed 18 tests. Two managed Canvas2d requests timed out without a result. The native fleet attempt failed before test execution with an HTTP 503 from the content store. Native compilation and Chromium gesture behavior await the combined build.
