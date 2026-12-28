# 🎚️ A live picture while an inspector value is dragged (plan, no list)

By reading; nothing built or run. Correction of my earlier "nothing paints it": the painter exists.

## What is there
- Opacity, layer blur and the four shadow fields already send `patchLayers` with `preview: true` on every change (`📌️panels/🔍️properties`).
- The canvas already paints a pending patch: `DrawingGesturePreview.effect` takes `SetLayerOpacity` and `ReplaceLayerCompositing` and applies them to the prepared scene (`preview_scopes`), for the touched layers only. Nothing is prepared again.
- **Why nothing shows:** the patch is stored in `session.field_preview`, and the session of a bounded command is thrown away (the same cause as the arrow keys).

## Step 1: opacity, blur, shadow (cure, recommended for the first real version)
Keep the pending patch per app instance, as `held-arrow-key` keeps the held press, and hand it to `preview.effect` in the canvas render.
- Cost: the same three places as `held-arrow-key` (session, bounded job, render), about 30 lines, one law (preview paints without writing; commit is one edit; Escape drops it).
- To settle: the patch must go when the selection changes, the document moves to another revision, or the control loses focus without a commit.

## Step 2: colour and stroke width (first real version if the controls are sliders or a picker that drags)
Same pending patch, two more cases in the painter, like the gradient drag that already overrides `node.fill`.
- Fill and stroke colour: override the paint of the touched nodes. Cheap.
- Stroke width: override `node.stroke`; dashed, aligned and arrowed strokes are outlines and go through `preview_decoration`, as the node drag does, within its step budget.
- Cost: about 80 lines plus the inspector sending `preview` for these fields, and one law per field comparing the preview records with the records after commit.

## Step 3: size (width, height, radius, font size): later
These change geometry: the shape's segments, or the text layout, must be made again for the touched layers (as the text draft and node drag do). Feasible for a few layers; for a large selection the frame would stall, so it needs a layer bound above which only the committed value shows. Cost: the largest of the three; a decision of its own.

## Running cost
One bounded command and one render per change. The render touches only the patched layers; the shell must send at most one change per frame (not checked whether the input does that today).
