# Norm Held Route Pages

The held Play root and live copies of the five affected route test files were byte-identical before this change. Seven direct Playwright page creations in bridges, hourly, PV, symbolic and type 5 now use `openNormRoutePageV1`, with the same locale and viewport. The helper installs held publication routing when `PLAY_E2E_RELEASE_ORIGINS` is present and preserves ordinary page creation otherwise. The existing route interactions, checks, selection and timeouts are unchanged.

The full local Norm browser-routes and Play release-acceptance suites failed before the change (run `20261220T093653508Z-36984-0ja7z2`: 40 pass, 61 skipped, one failure) and passed afterward (run `20261220T093719741Z-38155-0teqor`: 41 pass, 61 skipped, zero failures, 299 assertions). Hosted browser cases were skipped because no Play origin was provided; this result does not establish hosted route behavior.
