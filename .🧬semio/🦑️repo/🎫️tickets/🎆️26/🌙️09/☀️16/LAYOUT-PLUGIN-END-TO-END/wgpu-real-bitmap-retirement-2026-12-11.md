# Chromium Reference Bitmap Retirement

The current actual pumpAsset and referenceImageBitmapForStage declarations were extracted with the pinned TypeScript parser and executed in real headless Chromium with controlled host and decode ports. For both worker decode and page fallback, a real 2×3 ImageBitmap was returned by the asynchronous decode, Source ownership was retired before custody checking, and the bitmap measured 0×0 afterward. The response was aborted and neither rows nor a seal were published. Run 20261210T231940812Z-82197-iea4td.

The browser object and close behavior are real; asset networking, Source authority, decoder and row staging are controlled boundary doubles. This is not a mounted WGPU or full browser journey. The reproducible script is wgpu-real-bitmap-retirement.mjs.
