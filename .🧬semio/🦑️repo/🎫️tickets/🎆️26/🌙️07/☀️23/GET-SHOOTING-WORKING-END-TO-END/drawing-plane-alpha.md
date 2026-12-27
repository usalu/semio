# Drawing-plane alpha picking

Restored the missing alpha-pick predicate for the drawing canvas. It maps texture UV coordinates to top-origin canvas pixels, rejects invalid coordinates and malformed buffers, and selects pixels with nonzero alpha. The inferred mapping follows the existing CanvasTexture and drawing UV geometry; no earlier implementation was found in HEAD.

The focused test failed on the missing import before restoration and passed afterward (one test, sixteen assertions). Neutral vectors cross-check canvas UV orientation with Three.js Texture.transformUv. Full production release verification is being handled by the coordinating worker.
