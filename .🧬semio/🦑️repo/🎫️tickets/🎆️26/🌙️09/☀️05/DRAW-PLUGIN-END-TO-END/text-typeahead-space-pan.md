# Text tool Space-pan focus

Draw enables text type-ahead for its text utility. The canvas type-ahead listener previously treated a Space-pan pointer release as text placement, focused a temporary textarea, and also treated Space keyup as placement. The mounted React regression reproduced focus theft before the change in run `20261230T091342627Z-70603-ocr57f`.

The listener tracks pointers that began while Space owns canvas panning and ignores both that pointer release and its Space keyup; it keeps this state through scene re-renders and handles either release order. Ordinary pointer placement and Enter/Space keyboard placement remain supported. The neutral `type-ahead-pan.json` fixture is checked independently with SQLite. The real mounted type-ahead suite passed 18/18 in run `20261230T091616566Z-85249-oo18gr`. This was a renderer test; it did not run a real browser or the native guest.
