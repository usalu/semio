# Image texture recovery

Chromium WebGL2 rendered a red PNG image identically before and after context loss with each of Three Texture(HTMLImageElement), Texture(ImageBitmap), and CanvasTexture. With the original texture retained across restoration, later texture disposal returned WebGL error 1282 (INVALID_OPERATION) for all three; rendering and material disposal returned zero. The production image store normally creates a Three Texture over an ImageBitmap.

Calling texture.dispose() synchronously in the loss event, while retaining the same texture and decoded source, allowed Three to reupload it after restoration. All three source kinds then rendered identically and their later disposal returned zero. The test does not close the ImageBitmap during retirement.

Run repo tools exec --light bun -- <ticket>/image-texture-recovery-browser-check.ts from the workspace root.

The production image store was then exercised with its default PNG ImageBitmap decoder and two simultaneous renderer scopes. Both textures shared the decoded source but were distinct objects. Losing one context and calling that scope’s retireGpu() produced disposal counts [1, 0]; the other renderer continued drawing red while the first was lost. After restoration both rendered identical red pixels, and drawing and releasing both scopes produced GL errors [0, 0]. The store emptied after both releases. This test invokes retireGpu from a real canvas loss event; canvas-device hook wiring is covered separately. See image-store-recovery-browser-check.ts.


## Viewport ownership and render targets

World viewports share the decoded bitmap. Each canvas owns its texture uploads, so retiring one canvas leaves other views live. The canvas device retires uploads synchronously on context loss, before explicit retry, and on detach. The decoded picture and active leases remain available for restoration. Owned mesh textures participate in the same viewport retirement.

The original scope test failed before viewport ownership existed. Fifteen Bun image and material cases passed afterwards. Fourteen mounted cases passed for canvas fault and retry behavior, image faults, and render state. Chromium verified the production image store with two simultaneous renderers and the default ImageBitmap decoder. It restored the affected texture and released both scopes with zero WebGL errors.

A separate Chromium test reproduced deferred cleanup errors for image-based lighting (1282 when rebuilding its PMREM) and ambient occlusion (1282 when releasing the reused depth target) after context restoration. The mounted production effects retire their GPU targets synchronously on loss and rebuild after restoration. Their pixels matched before and after context restoration, and draw and release returned zero errors. See `render-target-recovery-browser-check.ts`.
