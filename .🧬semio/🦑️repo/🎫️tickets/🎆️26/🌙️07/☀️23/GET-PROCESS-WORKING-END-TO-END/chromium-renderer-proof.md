# Chromium Renderer Proof

The Chromium acceptance runner selects the renderer-inputs manifest for its exact publication candidate when present. It passes the manifest to the shared renderer proof helper, enables a larger resource timing buffer before navigation, and captures resource URLs after the reorder. The report retains the proof and rejects a missing or malformed proof, a different manifest digest, a changed manifest, or an unexpected module set.

The focused browser-free controller suite passed all eight tests, including proof binding and malformed receipt cases. This check did not launch Chromium or establish a real browser acceptance result.
