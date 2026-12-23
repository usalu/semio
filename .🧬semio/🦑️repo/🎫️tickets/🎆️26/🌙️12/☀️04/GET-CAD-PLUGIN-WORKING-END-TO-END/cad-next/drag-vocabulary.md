# Drawing by press, drag and release: vocabulary (addition to `interaction-richness-contract.md`)

- State field `"release": "click"`: letting go after a press and a drag of more than 5 screen pixels is the next click (a `pointer.move` and a `pointer.down` at the release point). Without the field, or after a shorter way, the release means nothing. Clicking point by point is unchanged.
- A tool with such a state makes its viewport report the release (`engagementDrag`), which sends `worldPointerUp`.
- The place of the press is kept in the context field `pointerPress` until the release.
- Pointer events may carry `unitsPerPixel` (metres one screen pixel covers) and `shift`, `ctrl`, `alt`, `meta` (present only while held).
- `scene.snap`: with `event.alt` it answers the point itself, kind `none`. With `event.unitsPerPixel` its reach is 12 pixels (at most 8 m) instead of `tolerance`; without it `tolerance` holds as before.
- `shift` is each tool's own constraint, stated in its prompt: a line or wall runs straight or at 90 degrees, a rectangle becomes a square. It is read from `event.shift`, so it ends when the key is let go.
- Fixture: `🎬️interaction-spec/🧪️tests/🧫️fixtures/🤏️drags`: a drag gives the same session as two clicks.
