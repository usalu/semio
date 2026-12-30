# Norm route release page custody

Managed Bun run `20261221T060431519Z-40604-bqynte` failed the Play release route custody contract for seven direct `browser.newPage` calls. They bypassed the shared release origin routing installed before navigation by `openNormRoutePageV1`. Replaced those page creations in the five files below; locale, viewport, navigation, selectors, and route setup remain unchanged.

- `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️bridges.ts`: `a47a28611fd2d7211fbd4105b4cdb20cf87abf832318c367465f268e141c5694`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️hourly.ts`: `679e84df12882a4a2f05f5a26aea8b5ea96aa2a92dc6a4398397631c37c2799b`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️pv.ts`: `2467ae16354cb4c78564436f8b54a0758c5ee2e310adaf21fd6caaa2ebf2f016`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️symbolic.ts`: `efc2ec5b7e8e54ca5bb134d2e6a75967635f86491aea60d000ae31bbbb3c4d77`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️type5.ts`: `bbbcd492469006eff9856262c4a057b9615dbab0cec77cf6419debf3be70e40b`

Managed pinned Bun run `20261221T060601906Z-44862-zbjz3n` passed the release acceptance and browser route suites: 41 passed, 61 skipped, 0 failed, 299 assertions. The formerly failing authored route/release driver contract passed. Browser cases were skipped without a release origin, so this is not a browser E2E result. The independent Python oracle in the suite passed.
