# Journeys 3, 7, 14 and the viewer's setCamera (2026-12-29)

## 3 "dragging the 3D view did not turn it": journey wrong
`orbit` started at 30 %/25 % of the canvas, which the Catalogue panel covers in journey 3. It now starts there only while
the canvas is the topmost element at that point, else at the centre.

## 14 "the reload changed the position": app wrong
The program's fit revision is the active model plus a count of framing requests that starts again with each program
start, so after a reload it never matched the kept one and the host framed anew. The kept view now also names the shapes
it framed (`worldFramedContentV1`). Where a restored view shows the same shapes, the revision the program gives them is
the user's own too; another model or a later request still frames.

## 7 "models fill 0.65 %": app wrong
The reopened view was the right one. The terrain GLB has no material and was drawn as glTF's white metal, white on
cream. The React host now gives the specification's default material (white or black) the neutral surface, as
`SceneAuthoredMaterial3d::or_neutral` (WGPU) and `viewport-readability-result.md` already say.

## Viewer setCamera
`reportShotViewport` and `reportCamera` now honour `World3dCameraSyncContext`, as the debounced lane does.

## 11: an orbit released over a floating pane was not published: app wrong
three's orbit controls hear the release on the document. A mouse press is deliberately uncaptured, so the release goes to
the element under the pointer, and a pane stops it there: the gesture never ended and later hovers kept moving the
camera. `endWorldOrbitPressesV1` tells the controls of any release they did not hear (and of a cancel elsewhere or a
window blur) as a `pointercancel` on their source. Releases they hear are untouched. Cases:
`world/🎨️r3f/🎬️canvas/🖱️pointer-capture/press-release-cases.json`.

The WGPU renderer keeps no view across a reload at all, so it has no revision mismatch: it frames anew every time.

## Seen, not changed
- `World3dHost/🧫️fixtures/🎨️gltf-material.json` has no reader; the gltf-material test reads
  `🧪️tests/🧫️fixtures/🎨️gltf-material.json`.
- Journey 3's framed share of 3D view counts the Inspection panel's text where the panel is open.

## Later: view size, short viewports, shot frame
- A kept view records `posed` and the viewport it was seen at. A posed view keeps its pose and the zoom is converted so
  its shot frame holds the same (`worldShotZoomAtViewportV1`); one that is the fit of the model is fitted again.
- One device rule (`elementsSurfaceDeviceForViewport`): a viewport 767 wide or less, or 499 high or less, is a phone.
  The WGPU dock (`mode_dock_device_for_width`) still decides by width only.
- The shot frame is one module, one fixture and one test again.
