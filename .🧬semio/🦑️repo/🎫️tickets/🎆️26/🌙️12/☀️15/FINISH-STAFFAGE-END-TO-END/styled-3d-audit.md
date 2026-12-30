# Styled model browser audit

26 December 2026. Headless installed Chrome at 1280 × 800, English, reduced motion. Compared baseline 127.0.0.1:18765 to candidate 127.0.0.1:18771 for reclaimed cast-iron bathtub, retro style, 1:50, footed-key pose, dark-line front view.

- The rendered 2D SVG markup matched exactly after loading completed.
- Both 3D canvases appeared and accepted a pointer drag. Their PNG screenshots were 27,729 and 27,730 bytes, respectively; bytes differed, so this check does not establish pixel equivalence or quantify the difference.
- Both styled GLB downloads were 1,203,904 bytes and the Khronos glTF validator reported zero errors for each. Equal length is not byte identity.
- No page errors, failed requests, or HTTP responses of 400 or above were observed during this flow.
- This is one fixture and one style; it does not verify all assets, styles, browsers, or performance. The drag was accepted without a timeout; no quantitative responsiveness measurement was made.

Probe: styled-3d-audit.cjs; run through repo tools exec --light node.
