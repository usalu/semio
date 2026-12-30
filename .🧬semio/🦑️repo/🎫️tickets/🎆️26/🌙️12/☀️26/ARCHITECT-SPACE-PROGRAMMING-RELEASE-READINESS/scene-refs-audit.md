# World3d scene reference setup

Six authored World3d suites import the absent scene-refs side-effect module. No exact retained copy or canonical renderer test implementation was found. Each suite replaces the WebGL/fiber seam locally while mounting its children in the DOM.

Diagnostic receipt 20261228T091621486Z-87183-a5tn7l resolved the missing import to the existing React port only to observe behavior; it is not a proposed repair. It produced 20 failures and 27 passes across three suites. A DOM group reaches bindWorldInstanceRootMatrix, whose actual Three Group contract requires userData, matrix, position and updateMatrixWorld, and crashes. Other failures and jsdom canvas diagnostics also remain. A blank side effect or merely adding userData would not exercise the real Three objects. The scene test seam needs real Three-object reference and hierarchy custody; no canonical existing implementation was established in this audit.

## Adapter in progress

The authored test entry and Three-object adapter are present under World3dHost/🧪️tests/🧊️scene-refs. Vitest must load the entry as setup before transformed JSX. The adapter scopes interception to World3d test paths, forwards scene refs to actual Three objects, preserves plain scene JSX where no ref is present, and retains a real Group chain through intermediate scene nodes. It does not patch DOM prototypes. The owned renderer configuration is not yet changed.

Receipt 20261228T092050573Z-774-t3vep2 passed the first real Group/Mesh lifecycle test. Receipt 20261228T092127992Z-2603-nymaxd passed the adapter, gesture-bar and marquee suites but had four component failures (one JSX shape issue since adjusted and three Escape behavior failures). Receipt 20261228T092305207Z-6981-kxbov5 passed the nested Group lifecycle case but component collection hit missing PaneOverlay. The latest adapter changes retain objects across rerenders and rebind changed primitives; the same scoped test now checks in-scope SVG and an unrelated SVG isolation test. They remain unverified: both local and root light retries exit 75 on sealed-group incoherence. No normal-runner integration or passing claim is made.

After that checkpoint the unverified adapter also gained empty intermediary Group cleanup and an assertion that the detached root has no children after unmount. The sealed test gate still applies.

## Verified integration

The Node-owned scoped Vitest invocation `20261228T094608696Z-20752-jvmz5t` passed 116 cases across nine suites. The existing precise lifecycle test now exercises object identity after a mesh geometry change, rebinds an actual replaced primitive, and verifies that the disconnected hierarchy is removed. Real DOM and SVG remain normal in unrelated tests, and an SVG inside the mounted scene also receives an SVG DOM ref. The shared renderer configuration registers these focused cases and the per-file scene ref setup. Ordinary repo test policy still needs the coherent sealed test runner; the managed Node invocation used the scoped config.

The broader suites exposed real World3d faults. Idle Escape now clears the addressed drawing's existing selection while leaving modified or repeated keys, passive panes and an open engagement to their owners. Terrain HUD receives the existing shell/document locale and no longer faults the World3d canvas surface and hide its controls, heatmap legend, or mismatch notice. Native rendering is outside these DOM-scene tests.
