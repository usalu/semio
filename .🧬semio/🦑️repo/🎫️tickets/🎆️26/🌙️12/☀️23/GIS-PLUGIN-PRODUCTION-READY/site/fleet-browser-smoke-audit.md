# Fleet browser smoke audit

The fleet interface supports signed `fleet run test-file` for an eligible checkout test, but its operands are test paths. The current `site/tests/acceptance.mjs` dry-run routes as a plain test and requires an origin argument; it is not a declared exact-candidate browser action. No route was identified that supplies the locally staged n4 bytes to a worker under their exact hash. A host-local HTTP server was not exposed and no files were transferred.

At approximately 19:14 UTC, g1-m22 had headroom and an idle execution worker, but the fleet section says it is normally drained for unsent files and only temporarily lent for compile units and plain actions until 19:18 UTC. Browser availability and exact candidate custody were not established. Do not lift or extend the hold. A historical m21 record names Chrome for Testing, but that is not current readiness evidence.

The connected Sites tools govern ChatGPT-hosted Sites and do not establish an existing private staging endpoint for this GitHub Pages candidate. A safe remote smoke would need an expressly supported candidate artifact custody/materialization route, hash verification at the worker, a declared browser test and an eligible browser-capable worker. None was demonstrated here. No remote execution, transfer, browser launch or configuration change was made.
