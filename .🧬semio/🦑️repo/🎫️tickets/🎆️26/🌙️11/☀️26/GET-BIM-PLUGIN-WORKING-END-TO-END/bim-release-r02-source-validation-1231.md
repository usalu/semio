# BIM release revision r02 source validation

## Viewer authority and native fixture

The Viewer now takes its tool IDs from the same publication contract table passed to the framework registry. Each tool's permitted publication remains explicit. The [candidate change](bim-viewer-single-roster-review.json) preserves all ten corrected WindowConfig contracts. The [shared worktree change](bim-viewer-single-roster-shared-review.json) preserves the eight contracts present in that source and uses the same derivation. The shared source readback matched the reviewed postimage in run `20261231T185149424Z-33913-8lxmul`.

The [curved-crop native fixture correction](bim-view-curved-crop-native-schema-review.json) supplies `PlanLinework.pens` and `PlanRegion.fill` from the exact frozen schema. The [schema preflight](bim-curved-crop-native-source-preflight.md) verified the relevant source dependencies and test module route. The shared worktree uses a different linework schema and keeps its matching fixture.

The [source contract checks](bim-release-source-contracts.test.ts) compare fixture constructor fields with declarations parsed from the frozen source, verify both Viewer rosters and check that each Editor tool has one nonempty lane set. The combined run `20261231T185139644Z-30921-3ey9vn` passed 11 tests and 168 assertions. The [Section type audit](bim-section-successor-type-audit-1231.md) found no definite mismatch in the inspected type aliases, controlled-retirement drivers and grid shapes. Rust compilation, derive expansion, native fixtures and mounted Viewer execution remain pending.

## Exact release route

The 89-path revised review `🗑️generated/bim-release-review-r02.json` has SHA-256 `37c66a369c5b9adf5b2ccca7e09ba26ac19dc7896041f433d70adb985c2075a3`. Run `20261231T185031900Z-11846-6kscd2` verified all 42 staged replacements, 14 frozen replacements and 33 additions with no preimage mismatches. The prior route audit found all 219 reviewed postimage objects present and valid, all release tooling preimages aligned and the mounted DXF gate's five pinned source files matching the projected tree. No audit executed the native gates.

The new selection SHA-256 is `73efe0818b2982465589de091aecb9e68bde86bcad1d2750c5ca0a6298ac61f9`. It links to the first successor and preserves the original 76-row selection, first successor selection and runner bytes. The earlier continuation had produced no source receipts when it handed over the lease. The [revision continuation](bim-release-revision.ts) uses the same native verifier and preserves the seven source layers, final tooling projection, package gate and candidate evidence route.

At 18:52 UTC run `20261231T185200759Z-36968-4ei61n` confirmed live native resolver `20261231T160934492Z-52946-eoa579`, native verifier `20261231T161052548Z-55134-vdpc9z` and revised continuation `20261231T185050557Z-17314-ud6g2h`. The resolver remained at lock 248 of 254, waiting for host admission at quick-mask Rust. The capacity sample reported eight grants, twelve waiters and negative headroom. There was no candidate source receipt or new Pages installation. The local Pages descriptor remained `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. The [installed-baseline Viewer failure](bim-viewer-baseline-and-release-successor-1231.md) still needs verification against the rebuilt candidate.
