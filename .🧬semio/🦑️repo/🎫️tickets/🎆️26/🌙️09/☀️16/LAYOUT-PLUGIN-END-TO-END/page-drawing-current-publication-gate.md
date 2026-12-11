# Page Drawing Current Publication Gate

The React mounted Page Drawing launcher now requires `current` scope and `SEMIO_LAYOUT_PUBLISHED_ONLY=1`. It checks every component source recorded by the existing receipt against the live tree, requires the explicit critical Layout/Drawing/renderer-owner roster to exist in that receipt, and compares the explicit Canvas2dHost and framing source roster with the selected source root before and after acceptance. It refuses auto-repair for this journey. Other ownership and Width modes retain their prior policy.

Once a fresh exact component is published, invoke from the workspace root with `SEMIO_JOURNEY_DRIVERS=editor-page-drawing SEMIO_LAYOUT_PUBLISHED_ONLY=1 repo tools exec bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/layout-published-browser.mjs <sealed-source-root> current <fresh-output-name>`. A verify-only variant appends `--verify-only`. No current publication is available yet: the prior receipt differs from current source, and its roster omits newly created preview and dispatch files.

AJV-backed neutral policy, full-roster, missing/absent/stale and renderer-source cases passed in `20261210T201010356Z-23063-sv2lvy`; the existing exact-current gate cases passed in `20261210T200857726Z-21587-575h4e`. No browser was started. This React proof does not attest a compiled WGPU renderer.
