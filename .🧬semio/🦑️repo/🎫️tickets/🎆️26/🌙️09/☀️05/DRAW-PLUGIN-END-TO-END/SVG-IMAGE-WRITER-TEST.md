# SVG Image Writer Test

The SVG 1.1 TypeScript and Rust writers declare the XLink namespace and emit image data through `xlink:href`. The image test queried unqualified `href`, producing null even though the data was present. The test now reads the namespaced attribute, checks the PNG data URL, decodes its exact pixels with Sharp, and verifies Sharp renders the SVG pixels within one channel value.

Focused Bun test: 10 passed, 0 failed (61,908 assertions).
