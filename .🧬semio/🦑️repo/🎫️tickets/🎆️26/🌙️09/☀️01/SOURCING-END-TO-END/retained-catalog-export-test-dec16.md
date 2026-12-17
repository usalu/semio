# Retained Catalog Producer Export Test

The held source cut `92341095ddbd` already exports `withRetainedMaterializedTrustedCatalogProductionV1`, and its sibling bootstrap-publication owner imports it for the retained isolated candidate. The same cut contains the unchanged test that incorrectly expected this function to be private. The failure preceded the extension-selection change.

The test now checks the actual exported boundary and its retained candidate caller. Its existing checks still exercise the issued Host/source scope, matching asset digest, actor scope, forged Host refusal and single qualified publication. The private internal strategy remains private. No production code or running Hub was changed.

The original five-file suite failed 14/15 (`20261216T181446606Z-20522-0zjvuc`); the exact same five files passed 15/15 with 233 assertions after the test correction (`20261216T181604852Z-21635-ytthzm`). Changed only `🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🧪️tests/retained-body.test.ts`.
