# Gallery and Viewer source drift audit

Compared live source to /Users/ueli/.l/3f08/c/0fef00e9fcdb. The actual Canvas2dHost/🟦️.tsx dropped the frozen CanvasGalleryV1 and canvasGalleryV1 import, gallery derivation, mount, focus handoff and action dispatch. Current lines 88–115 make the container focusable and render CanvasColourVisionV1 unconditionally; gallery/🟦️.tsx still exists byte-identical and dispatches item.activate on click and keyboard at lines 79 and 85, but this host no longer invokes it. Thus the frozen native Frames photo controls and their activation path are not routed by the live host. This is a source comparison; no browser test was run.

Every live file under the Remodel Viewer subtree and shared IO views subtree was byte-identical to frozen, including the photo preview scheduler, cache, job and cached gallery texture path. This comparison does not establish that transitive framework dependencies or actual runtime output match.

The live editor examples and set-active-example command subtrees, editor gallery scheduler and artifact-editor controller, and shared thumbnail job subtree were byte-identical to frozen. The assembly example command still validates and prepares components and instances before placing them in the snapshot. This does not prove that the entire transitive assembly or host route matches.
