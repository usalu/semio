# Viewer startup reproduction and corrected release handoff

## Installed Pages baseline

I served the actual local Pages checkout over loopback and tested it in Chromium. The release descriptor remained SHA-256 `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. Run `20261231T183438605Z-85561-jhjrap` showed that the installed Editor used direct window slots while the smoke expected only instance-qualified slots. It also reproduced a Viewer startup panic.

The smoke now recognizes [both window slot forms](site/window-surface.mjs) and reports the BIM actor trap as it happens. Re-run `20261231T183956086Z-46277-49yqfq` mounted Editor Plan, World, Section and Schedule and accepted a project name edit in a fresh browser context. All four Editor windows were ready after approximately 121 seconds on this pressured host. The Viewer failed with `interactive-job.publication-contract`, and the shell displayed Plugin Recovery. These are observations of the installed baseline. The opening time is not a controlled candidate performance result.

## Corrected candidate source

The sealed source added `SET_SUN` and `SET_VISUAL_STYLE` to the Viewer factory. It provided publication contracts for eight tools while declaring ten. The framework requires exact coverage. The [Viewer contract fix](bim-viewer-publication-contract-1231.md) adds the two typed window-configuration contracts and keeps all ten lanes registered. Its SQLite and source checks cover the missing contracts, tool-to-payload mapping and reviewed postimage. The real Viewer must still boot in the rebuilt candidate.

The release follow-up also carries the applied [curved-crop fix](bim-view-curved-crop-shared-review.json) and [empty-hover fast path](bim-plan-empty-hover-1231.md). Crops now use analytic bulge bounds, including the closing edge of closed paths, so an arc can enter the frame even when its endpoints remain outside. Plan rendering skips its full hover-mark scan when hover is empty. The sampled SQLite geometry fixture covers opposite arc directions, major arcs, tangency, open tails and closing region edges. The native fixtures remain unrun. The [bounded annotation scan](bim-annotation-source-scan-review.md) is a separate preparatory layer. It has no scheduled preview consumer, so it remains outside this selection.

## Release handoff

The original 76-row review, runner and append-once selection are preserved. I stopped its dependent artifact and evidence observers before they began source assembly. The new [release continuation](bim-release-successor.ts) reuses the same native resolver and independent verifier, with a new append-once selection. The approved native prerequisites, tooling projection, package gate and mounted, browser, speed and upgrade evidence checks are retained.

- The 89-row successor review has SHA-256 `73238890b0ac9d9734df580925c20d625ffde9a1ff93efc3d0efc6796fe45d05`. Run `20261231T184422973Z-7213-91946b` matched all 42 staged replacements, 14 frozen replacements and 33 additions.
- The successor selection has SHA-256 `e8064ccb3677ffa72bf008cc392126214abcd85c49a4c58714205bf38d6b641f`. The [handoff check](bim-release-successor.test.ts) verified the preserved predecessor, frozen anchor, seven reviewed layers and Viewer repair. The combined run `20261231T184536550Z-27612-osoj9l` passed 8 tests and 131 assertions.
- Run `20261231T184513000Z-20895-dbeehn` confirmed live native resolver `20261231T160934492Z-52946-eoa579`, native verifier `20261231T161052548Z-55134-vdpc9z` and successor `20261231T184436563Z-10707-4az66p`. The native resolver reached lock 248 of 254 and was waiting for host admission at quick-mask Rust. The successor owns the downstream assembly and evidence route. A candidate source receipt and a new Pages build were still absent.
