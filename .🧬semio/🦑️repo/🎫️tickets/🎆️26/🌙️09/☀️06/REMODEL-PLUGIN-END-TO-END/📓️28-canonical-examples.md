# Canonical Examples selector

The 02:08 Chromium journey reported the standard Examples dropdown absent. The Remodel product declaration explicitly hid `framework.exampleSelect`; the shell suppresses the selector when that ID is hidden. The separate sample offer is unaffected.

Removed that hidden ID from `✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🛍️product/🔣️.json` in live and the private shell tree. The Remodel entry imports this declaration directly and passes it to the shell boot; its Vite variant uses that entry.

A JSON assertion failed before the change and passed in both trees afterward. The existing Chromium journey already asserts the dropdown and example selection; it must be rerun against the repacked candidate. No build or browser validation was performed after the change.

## Opening progress

The document opening dialog in live and the private shell now displays localized completed work units when the native replay reports an unknown total. The progress bar remains indeterminate; known totals retain the byte extent and a localized count. Cancel remains unchanged.

Added a language-neutral JSON fixture and cases using the existing React component suite and dom-accessibility-api. The suite could not start because its pre-existing followers.json import is missing. A standalone test was rejected by the repository test router because it is outside the configured Vitest include. No passing component or browser run is claimed.

The isolated ticket Vitest configuration ran the React and history-status checks: 4 passed, including English and German work counts, determinate extent and accessible cancellation. The coordinator observed Chromium progress and cancellation on port 51703 with retained saved bytes.

The separate history reprojection status formatted a zero-total document load as “of 0”; its kernel formatter now shows localized work units in that case, preserving fault precedence and wire values. It has not yet been verified in a repacked browser.

## Mesh export route

The reconstruction journey targeted the old File menu exportMediaFile command, which the Remodel product hides. The authored Export panel offers GLB through exportMeshFile. Chromium on 51703 showed the GLB row disabled before the finished sample loaded, enabled afterward, and its Export button downloaded remodeling.glb without a browser download failure. The journey trigger now uses that row and retains the GLB parser; its syntax check passed. It has not yet been rerun on the 36-photo reconstruction.

## Tool journey export and backup

The tool journey now uses its Export-panel GLB row and the browser Download backup action, replacing hidden File-menu commands. The NodeIO geometry parser remains in use. Syntax check passed. A Chromium simplify run on 51704, pinned to fd50b385, imported its sphere and downloaded a 246,432-byte GLB through the new route; the complete edit and undo step remains in progress.

Independent glTF Transform NodeIO parsed that baseline GLB as one primitive with 5,120 triangles.

The strict fd50 Chromium simplify rerun passed in 70.6 s after correcting the Finalize trigger. The exported geometry changed from 5,120 to 1,000 triangles, and the test verified Undo restores it.

Viewer audit: current live and release-source viewer model and inspection controls files have identical hashes. The viewer source constructs the tested point-colours ID, conditional on sparse results and readable inspection data, and on the 3D view being selected. The failed screenshot shows the loaded model but no inspection controls; the retained data condition and whether the current source exactly matches the older built core remain unverified.

## Texture resizing

Against 51704 the finished sample exported a GLB with a 2048 × 2048 original texture and a 1024 × 1024 selected variant; glTF Transform and sharp independently read the image. Original OBJ texture also measured 2048 × 2048. OBJ 1024 failed twice to download; an isolated retry confirmed an enabled row dispatches exportMeshFile but produces interactive-job.undecodable-fault / job-session.terminal-fault and a transient refusal. The generic worker fault hides the native cause. The OBJ texture gate remains failed; no source fix is established.
