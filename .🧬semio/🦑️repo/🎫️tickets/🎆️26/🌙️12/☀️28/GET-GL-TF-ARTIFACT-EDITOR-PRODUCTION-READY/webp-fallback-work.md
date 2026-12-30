# Optional WebP decode fallback

The glTF scene material now publishes a core-image fallback reference for a selected optional EXT_texture_webp image when the core image is readable. A required WebP does not publish that fallback, and a required declared WebP whose source cannot be admitted no longer silently selects core. The original model and its source bytes are unchanged.

World3d keeps the preferred texture's pending state until decoding succeeds or its fallback settles. It tries the core image only on a preferred decode fault, retains the original slot's colour space, UV channel, sampler and transform, includes both image keys in the appearance signature, and does not start fallback after disposal. The schema describes the per-slot reference contract.

The new neutral renderer fixture includes a valid PNG, valid WebP and a truncated RIFF/WEBP-signed bitstream. Before the fix its fallback case failed. Sharp independently decodes the valid pixels and rejects the truncated stream; the renderer checks those pixels, valid-WebP preference, required-WebP failure and disposal. Ajv checks the slot schema. The focused renderer and image-store suites passed 8 tests and 47 assertions. The older image-store test now explicitly uses its synchronous scheduler seam rather than assuming the production 500 ms disposal delay is zero. The neutral Rust scene selection test covers optional, required and unavailable WebP but has not been compiled or run. Browser import/export and the full release smoke remain unverified.

## Native Chrome rendering check

The [isolated browser harness](pages-webp-browser-check.ts) bundles the production mesh appearance code and uses the default browser image decoder with actual Three.js WebGL rendering. Chrome drew exact red and green center pixels for the valid preferred and optional fallback cases. With the fallback omitted, the truncated preferred image left the correct fault and no texture map. The harness resolves the production coordinate constants at their leaf and substitutes the real Three.js constructors for the React scene host adapter. It bypasses glTF scene assembly and browser publication.
