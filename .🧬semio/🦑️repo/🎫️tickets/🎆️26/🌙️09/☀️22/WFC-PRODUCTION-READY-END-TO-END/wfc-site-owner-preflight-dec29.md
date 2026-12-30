# WFC site owner preflight, 29 December 2026

The live site owner has reverted together to the former external-picture page API. Publisher SHA-256 is `db7ca7deeab2a710d5e8dc0f8c96641287c03b3b1dcda30ed579d0ce30687861`; page renderer is `9d8b7e2d6634c21719d2e3e9f8c1d80b914179d4c5d258f3f31aeed0bb94d8ec`. The publisher import resolves because the renderer again exports `sitePicturePath`. The old source no longer parses the declared inline drawings or emits the rich social card and glyph icons; its staging copy also lacks source identity and inventory rechecks. Numbered compact promotion slots remain. The live schema lacks the rich glyph/card fields even though test declarations contain glyphs.

The existing fixture invoked through `repo` failed before rendering: the WFC site now sets `staticLocalStorage`, whereas the fixture supplies a custom packer. This failure does not by itself test the page regression. The live owner contains independent static-local-storage, document-example and promotion work that must be preserved.

The prior healthy source cut was readable initially; the archived publisher matched `47da960b26999697f1a00e60ec6aa3bf38611d07e2b6ba0ee8c3ea4552242a9f`, and its prefix was retained in process memory. The cut was deleted while inspection was in progress before its page and schema contents could be read. Restoring publisher alone would mismatch the live renderer and schema. No source was changed.

The verified command shapes remain in [native handoff](wfc-native-site-handoff.md) and [scoped catalog](wfc-scoped-catalog-audit.md). The publisher script still loads the specified contribution, validates the five variants, selects its local-storage packer automatically, and supports `promote --candidate <folder> --receipt-sha256 <sha256> --destination <folder>`. A new successful browser-site run must provide its own exact output directory and successful component source digest; the pin must be computed from its actual candidate receipt. No live Pages write or browser run was performed.

Two bounded independent fixtures also failed against live source: `site-reference-check.ts` accepted the missing canonical target (`canonical-missing`), and `site-stage-concurrency-check.ts` reported no staging progress even for the unchanged case. Both were invoked through `repo`; they stopped at their first assertion.

## Custody and current WFC site path

Restored canonical target checking, source identity/inventory rechecks and copy progress to the live publisher while retaining compact numbered promotion and local-storage behavior. The nine reference cases passed against jsdom and SQLite, and all six staging mutation cases passed against SQLite.

A separate [static-local fixture](site-static-local-contract-check.ts) publishes the actual WFC declaration using the ordinary local packer and a tiny module-entry shell. It verifies all five current image previews, receipt pin and tamper rejection, promotion to a disposable destination preserving CNAME and README, and active-version descriptor lookup in a separate release-assets publication. No real Pages files were touched.

The schema now permits an optional HTTPS origin and card; WFC declares its actual origin and PNG. The publisher validates its origin and 1200 × 630 PNG header before including the card; the pages emit canonical links and card metadata. The fixture was red on missing metadata, then passed with Ajv schema checks, actual PNG equality, canonical routes, invalid origin, absent or malformed card, and candidate preservation on failure. This does not claim the former inline drawing/glyph design was recovered or that a full WFC candidate was built.
