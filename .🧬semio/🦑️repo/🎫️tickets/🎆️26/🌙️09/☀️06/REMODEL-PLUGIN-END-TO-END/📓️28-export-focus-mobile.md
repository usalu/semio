# Export row keyboard and touch check

The current Remodel native Export panel describes one tree action per format; it is not a modal. Its GLB row is produced by `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📤️export/🦀️.rs`. The focused fixture `📜️export-focus.tsx` mounts the actual shared `UiNodeView` and `UiDocumentStore` with a controlled owner and asynchronous action, using a representative GLB row and the authored UI stylesheet. It does not execute the native command or a download.

Chromium and WebKit at 320 px accepted keyboard Enter and touch activation. Both marked the action busy while its controlled command was pending, refused a repeated activation, and cleared busy on settlement. Keyboard focus stayed on the button throughout and after settlement. Chromium also reached the action by Tab. In the managed WebKit environment eight Tab presses did not reach the action; the WebKit Enter test explicitly focused it, so it does not prove WebKit keyboard traversal. This observation alone does not establish a product defect or its cause.

The actual accessible action name was `Export: GLB · m, Y up`, with `data-slot=action` on the button; its row provides the specific identity. This differs from a pre-existing journey lookup for the exact accessible name `Export`. The release journey owner was notified. No product source was changed, and this result is not native Remodel release proof.

Run `📜️export-focus-run.mjs` through the repository light-tool Node route. Four browser/input cases passed in the last run.

## Same-environment native controls

The runner now uses the shared `exportRowActionV1` locator against the actual renderer row and passed again in both browsers for keyboard activation and touch. A separate page in each same managed browser placed an ordinary native button and input before the renderer. Across eight Tabs Chromium visited the native button, input, tree section and export action in order. WebKit visited the native input and tree section repeatedly but skipped both the native button and export action. This demonstrates that the observed WebKit behavior is not specific to the export button in this environment; it does not establish which browser or host preference caused it. WebKit activation and retention still passed with explicit focus. No production code was changed.
