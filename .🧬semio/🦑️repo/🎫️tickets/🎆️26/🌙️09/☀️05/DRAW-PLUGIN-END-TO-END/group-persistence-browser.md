# Group persistence browser journey

`group-persistence-browser.mjs` uses `group-persistence-fixture.json` to author two non-overlapping named rectangles with distinct colors. It imports the tiny SVG into a fresh browser context, attaches a fresh folder, records the initial event-log size, selects both real tree rows, groups through the mounted command form, verifies their order and nesting, verifies both solid color interiors using an independent canvas decoder, waits for the saved indicator and event-log growth, reloads and reconnects, and repeats the tree and paint checks. Finally it selects the recovered group, ungroups it, checks the two rows return to their original order, and checks their painted interiors again. The report names the supplied artifact identity and records screenshots, row metadata and log sizes.

Required flags: `--serve`, `--locale`, `--output`, `--artifact`. The output path must be fresh enough that its `document` folder does not exist and must leave the canonical folder path within 256 characters. Output belongs under the ticket’s `🗑️generated` directory.

`node --check` passes, and `@napi-rs/canvas` independently rendered the neutral SVG and verified both authored RGB samples. No browser or build was started. Live folder persistence, tree selectors, pixel checks and the fresh artifact identity remain unverified until the parent runs the harness.
