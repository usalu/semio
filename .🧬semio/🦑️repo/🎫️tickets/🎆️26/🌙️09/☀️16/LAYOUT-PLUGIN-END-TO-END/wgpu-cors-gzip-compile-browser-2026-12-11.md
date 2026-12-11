# Chromium Gzip Renderer Compile Progress

The current compileRendererModule and shared browserAssetDecodedLengthHeader declarations were extracted with the pinned TypeScript parser and run in real headless Chromium across separate loopback origins. The real CORS response hid Content-Encoding, exposing a compressed Content-Length of 2,086 bytes. Chromium decompressed and compiled the valid 2,100,014-byte Wasm module. Its progress reported wasm-compile 2 MiB at 0.06, with no percentage and no out-of-range fraction. Run 20261210T233031083Z-5331-7etok9.

HTTP gzip, CORS, fetch and WebAssembly.compileStreaming were real; the progress reporting port was controlled. This is not a mounted WGPU or full Layout browser journey. The standalone script is wgpu-cors-gzip-compile-browser.mjs.
