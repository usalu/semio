# Keyboard pixel editing accessibility

The mounted pixel editor is a focusable application with a localized accessible name and keyboard description. Cursor movement publishes a localized position through a polite status; source selection and gradient handle placement also publish their state and position. Escape cancels the active gesture before clearing selection. The editor itself does not own a modal boundary. This source audit does not establish how a real screen reader announces these events or verify the enclosing modal focus boundary.

The editor explicitly removed its keyboard focus outline without providing a replacement. Its focused edge now uses the same inset focus-visible outline tokens as existing framework controls and the tiled-map editing surface. The neutral selection-focus fixture checks actual mounted focus, accessible name and instructions, and the focus tokens. The test failed on the previous `outline-none`, then the entire mounted file passed (111 tests). JSDOM cannot verify the rendered ring or real assistive technology output.

Validation: `SEMIO_LANGUAGE=en repo tools exec --light bun -- node_modules/vitest/vitest.mjs run --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/live-wand.vitest.config.ts --reporter=dot`. Red focused run 20261228T111501984Z-54486-cw48rf; green full run 20261228T111515261Z-55062-eylmba.

The focus-outline source line has been included in the frozen successor’s queued compilation. The staging checkout retains the prior frontend. A packed visual focus check and real assistive technology remain unverified.

The packed Theme and Layout scenario now checks computed outline style, width and inset while the image editor has focus-visible. The unmodified staged R12 reproduced the missing outline in Chromium (`20261228T112521470Z-81560-bfhh8h`). This assertion will run against the compiled successor before publication.
