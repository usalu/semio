# Block2D → Puzzle2D mounted smoke

The `block2d-puzzle2d` scenario downloads a real Block2D catalog after importing an authored rectangular fixture into Block2D, feeds the exact downloaded bytes to the Puzzle2D catalog chooser, places the authored kind from the catalogue, and compares exported node geometry and handle templates after placement and redo, with absence after undo. The verifier accepts a managed `--puzzle2d-candidate`, verifies its owner or published route, serves it on loopback, and checks its receipt after the run. The receipt-qualified strict release driver now requires the scenario.

Run from the repository root with `repo tools exec --light python3 -- <ticket>/🐍️verify-pages-candidate.py <block-candidate> --scenario block2d-puzzle2d --puzzle2d-candidate <puzzle2d-candidate> --channel chrome`.

Focused checks: TypeScript run `20261230T042540356Z-6288-xqs6ah`; neutral oracle Bun test `20261230T042526057Z-2886-heg9w1`; independent Python JSON and IEEE-754 fixture verification `20261230T042540355Z-6290-dtdjla`; real verifier dispatch with mocked server and process `20261230T042526049Z-2885-rc9ir6`.

No browser or product build was started on this host. The mounted catalog format selector, picker, catalogue row, exported JSON shape, and undo/redo remain unverified against the selected current candidates. The smoke must pass there before the scenario can support promotion or make a claim about actual mounted behavior.


At 06:32 UTC the mounted driver adopted the Transfer panel behavior already verified on installed Block2D by `🧪️block2d-exchange-mounted.ts`. After a download, the Transfer panel can retain its Import and Execute controls. The new journey uses that live panel when present, opens the explicit Block action otherwise, and ensures Execute is visible before selecting the catalog format. Puzzle uses its dedicated catalog action. The blocked-picker retry is handled on both sides. The previous synthetic checks verified presentation, verifier dispatch and the strict 2D receipt gate, but did not exercise mounted selection or prove either cross-application transfer.
