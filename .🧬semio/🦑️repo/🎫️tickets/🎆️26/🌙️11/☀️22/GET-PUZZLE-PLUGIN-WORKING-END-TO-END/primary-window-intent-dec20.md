# Browser actor intents from additional primary windows

The focused strict TypeScript check found that an additional window of the primary session passed `undefined` to the required `InterpretedUiNode.onIntent` callback when its UI store belonged to a browser actor. The interpreter calls this callback for ordinary guest intents. The base window and the spawned-program windows already used the authority-checked browser actor port.

The base and additional primary windows now use the same intent selection, with each window's own surface ID. A local window still uses `onIntentStable`. An actor-backed window uses `onBrowserActorIntent` with the current document runtime key and the retained actor. Removed two unused register arguments at the `useModeWindows` call site.

The renderer suite now discovers the additional-window intent regression and both dock ownership wiring checks. The intent regression exercises the real `useModeWindows` hook and verifies that the additional window calls the retained actor port with its instance ID. It uses a test actor port and does not execute the compiled Puzzle guest.

The actor-window source suite now checks both primary store paths and their instance-specific intent bindings. The separate native Bun artifact-route suite fails at module load because its fixture imports `bridgeOwnedDocumentIdV1`, which the current spawned-program module does not export. The mounted dock focus tests and assembly forwarding test run in the React renderer suite.

The final focused renderer run passed 119 tests across ten files, including Board2dHost, World3dHost, dock routing and actor-window coverage. Strict TypeScript passed for the renderer files and test fixtures selected by the focused config. Logs are `🗑️generated/dec20-puzzle-renderer-final.log` and `🗑️generated/dec20-puzzle-renderer-typecheck.log`.
