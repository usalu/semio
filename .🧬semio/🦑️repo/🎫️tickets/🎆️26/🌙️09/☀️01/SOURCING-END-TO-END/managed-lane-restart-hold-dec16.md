# Managed Compiler Lane Restart Hold

Managed pooled and stable product compiler views previously released their exact lane after a body error without placing the restart hold used by component builds. Provenance retention published receipts before release, but did not protect the lane against later collection. The managed view now invokes the existing best-effort `holdLaneV1` while the exact lane is still held whenever its admitted body throws, including cancellation; successful bodies do not acquire a hold. The original failure propagates through the existing provenance-retention path. The collector already rechecks restart holds under its claim, and the next lane entry clears the hold.

The language-neutral `restart-hold.json` cases cover success, failure and cancellation. The focused real-lane test checks the hold before release, exact lane isolation, collection refusal, and re-entry clearing; a separate Python SQLite query independently computes the case verdicts. The initial focused test failed because the guard was absent; the complete compiler-lane test file then passed 4/4 (50 assertions), run `20261216T100443000Z-39254-4lpp0k`.

This protects lane-resident Cargo state for the existing bounded hold duration; it does not pin independent shared unit-cache entries, establish why the earlier lane disappeared, or change the already-running owner. No native build was started.

Changed files: `⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🛤️lane/🟦️.ts`, its `🧪️tests/🟦️.ts`, and `🧪️tests/restart-hold.json`.

The final guard uses one exception path and rethrows the original error. The independent final focused rerun `20261216T100549682Z-40304-kng21z` passed four tests and 50 assertions.
