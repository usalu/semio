# Chromium CORS Gzip Asset Read

The production streamAssetResponse declaration was extracted with the pinned TypeScript parser and run in real headless Chromium against separate loopback page and asset origins. The real CORS response hid Content-Encoding and exposed the compressed Content-Length of 85 bytes. Chromium decompressed 4,000 bytes; the method reserved the bounded fallback of 8,192 bytes and admitted and retained exactly the decoded body. Run 20261210T232735407Z-1537-j8qnbe.

HTTP gzip, CORS, browser fetch and BYOB reads were real; runtime credit and asset page ports were controlled doubles. This is not a mounted WGPU or full Layout browser journey. The standalone script is wgpu-cors-gzip-browser.mjs.
