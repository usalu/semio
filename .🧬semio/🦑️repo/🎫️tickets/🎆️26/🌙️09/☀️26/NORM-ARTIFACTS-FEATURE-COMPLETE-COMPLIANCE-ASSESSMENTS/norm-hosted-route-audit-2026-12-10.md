# Norm hosted browser route audit — 2026-12-10

## Result

No currently usable hosted Norm browser path was established on this machine. `lsof -nP -iTCP -sTCP:LISTEN` returned no listeners, and the process list showed no Play, Vite, or Playwright process. The audit process environment did not contain `PLAYWRIGHT_BASE_URL`, `SEMIO`, `PORT`, or `HOST`. These observations are local and time-sensitive; they do not prove that no remote server exists. No browser journey was run, no hosted success is claimed, and no new build or admission bypass was attempted. With no served route, neither the deployed plugin identity nor its packaged route could be verified.

## Existing route and invocation

`✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts` contains the hosted route suite. It reads `PLAYWRIGHT_BASE_URL` and skips hosted cases when it is absent; `NORM_ROUTE_IDS` optionally selects comma-separated standards. The driver opens `#<standard-id>` on the supplied origin and checks real browser evidence, including geometry, fixture round trips, archive acknowledgements, faults, pane mounting and translations. The EN 1992 route additionally checks remedy and undo. The suite also imports overview, hourly and PV browser cases. A source-only fixture/oracle success is not a hosted success.

The repository MCP `test_file` dry run resolved this file to a host-run plain `bun-test` suite, exit 0. Once an admitted Play instance serving the real built Norm plugin is available, the existing invocation is:

```sh
PLAYWRIGHT_BASE_URL=http://127.0.0.1:<actual-port> NORM_ROUTE_IDS=din4108 repo test-file -- '✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️.ts'
```

Use the actual authorized origin; omit `NORM_ROUTE_IDS` to cover all 15 route rows. Confirm browser cases executed rather than skipped and inspect failures and the served artifact identity. The browser cache directory `.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright` exists, but its existence does not establish a runnable browser or plugin. The older `📓️e2e-runbook-current.md` describes port 6091 and a manual pinned-app route; its claim that no Norm browser test exists is now stale and does not establish a live listener.

A separate `@semio-tech/norm-js:browser-acceptance` target runs a two-human editor/viewer journey and requires explicit `--hub`, `--serve`, `--out`, `--locale`, and `--kinds` arguments, including an output directory under `🗑️generated`. No hub or serve endpoint was established in this audit. Its target is distinct from the hosted standard-route suite.
