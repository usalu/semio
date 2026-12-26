# Relative assets in site checks

The checker previously treated a relative script, stylesheet, or image URL in a nested HTML page as relative to the site root. Browsers resolve it relative to the page. A valid nested asset could be rejected, and an unrelated root asset could conceal a missing nested asset.

The checker now resolves those URLs against the HTML page before checking the local file. `check-cases.json` describes two synthetic sites, and `check.browser.test.mjs` compares the checker outcome with Chromium loading each page. The first case failed before the change and both passed afterward with `SEMIO_FLOW_TEST_BROWSER_CHANNEL=chrome` via the repo tool runner. This test does not build or validate a release artifact.
