# Norm Release Browser Route Origin

Replaced seven direct `browser.newPage` calls in the bridges, hourly, PV, symbolic and Type 5 route suites with `openNormRoutePageV1`, retaining their original locale and viewport options. The existing helper installs the held release origin routes.

`repo tools exec --light bun -- test ./🏢️semio-tech/🎡️play/🧪️tests/🧪️playrelease/release-acceptance.test.ts` run `20261220T013433153Z-62668-r5kv9n`: 12 passed, 1 failed, 34 assertions. The authored Norm route release-driver gate passed. The sole failure was the independently owned unresolved ShellHost `../🎯️focus-window/panel-focus.ts` import while linking React renderer. This suite is a source and linkage gate, not a hosted browser acceptance run.
