# Local-site session source proof stage

The ks stage wraps the retained models, projection and stageLocalSiteSessionV1 publication inside withLocalSiteSourceProofV1, passing SEMIO_LOCAL_SITE_SOURCE_SNAPSHOT as the checkout digest. Its stage hook combines the source proof recheck with the existing live descriptor pair, identity and channel checks. Live taxonomy discovery, authored playground selection, and descriptor validation remain live; this does not assert that all site inputs are frozen. The proof owner is supplied by the separate ka stage and was absent from live source at inspection.

Light Repo Bun run 20261228T042617299Z-31306-mnf4us passed four extracted production route tests with 46 assertions. A neutral fixture, checked with Ajv and SQLite, covers pinned digest forwarding and source drift refusing publication; route tests also cover the original live descriptor checks and stage hook. The proof owner itself was stubbed in this test, so the complete held-snapshot integration and a local-site build remain unverified. No build or landing was started.

The initial stage path kb unexpectedly contained an existing site. Only newly created stage metadata, base and tree were removed immediately; site payload files were not edited. Verify the site inventory before reuse.
