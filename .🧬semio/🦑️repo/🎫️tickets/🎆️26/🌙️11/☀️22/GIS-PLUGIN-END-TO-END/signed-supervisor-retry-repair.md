# Signed Supervisor Retry Repair

Restored per-attempt supervisor and Hub log identification, exact status recording, retry classification, and detached resume against the owned supervisor. The source cut holder stays alive until the supervisor ends; no newest-global-log heuristic is used. The supervisor emits its Hub log path and emits signed acceptance only after every signed stage succeeds. The test mocks the Bun capture by script name and avoids a real workspace scan.

`repo tools exec --light node -- --test <ticket>/signed-retry-verdict.test.mjs` passed 2/2 (run `20261220T072437305Z-95278-cw49fn`); an independent SQLite status/marker oracle passed four cases. This is a mocked process regression; the live signed Hub run was not touched.
