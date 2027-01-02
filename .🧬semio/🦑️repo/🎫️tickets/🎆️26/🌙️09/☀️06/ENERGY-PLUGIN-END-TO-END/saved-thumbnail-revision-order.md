# Prevent a stale saved-head lookup from replacing the current preview

The Document Library can receive a new save while its initial saved-head lookup is still outstanding. A delayed result for the earlier revision used to overwrite a queued preview or cancel the newer export. The exact browser store guards prevented stale pixels from being published, but the newer save then had no thumbnail.

The browser tracker now remembers the highest revision observed for the active document handle. Both saved-head reads and live save notices pass through the same admission path. A delayed lower revision cannot replace an accepted newer revision. Changing the active handle resets this admission state. Retrying the current revision and using the exact saved-head transaction retain their existing behavior.

The neutral fixture covers a delayed read arriving before export and during export. Both mounted regressions reproduced the missing thumbnail with the former code in `20270101T053921909Z-78101-8s3k1m`. SQLite independently verified the accepted saved revision and Python XML parsing confirmed its rectangle width in `20270101T053955045Z-79467-bsu3d6`. The real browser-store/component harness passed 40 tests in `20270101T053955013Z-79465-3tt0vk`. The thumbnail keeper and departure tests separately passed 11 tests and 37 assertions in `20270101T053955028Z-79466-4sgetu`.

The raster test originally searched an unmanaged browser cache. It now resolves Playwright through the repository's managed browser tool. A real Chromium run used browser SVG decoding, canvas painting and PNG encoding. Independent PNG.js verified dimensions and painted pixels, and SVG script did not execute. That test passed in `20270101T054044536Z-81427-ki3k1l`. The Energy and site-publisher source-cut check passed in `20270101T054044553Z-81426-04ulov`.

The renderer race tests use a controlled native export handle. The actual Energy guest thumbnail export and candidate browser verification remain pending.
