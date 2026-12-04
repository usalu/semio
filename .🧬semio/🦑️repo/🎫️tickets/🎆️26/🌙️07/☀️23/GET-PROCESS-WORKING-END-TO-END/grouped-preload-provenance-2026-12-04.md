# Grouped Firefox Preload Provenance

The composite oracle and serial batch verify the report preload SHA-256 against the bytes supplied by the runner. Actions and interactions/cancel-load use actions-preload.js, utility probes use wu-preload.js, and load-trace/role-cycle use the inline default. Shell command substitution removes trailing line feeds from file-backed preload values; the separate reconnect preload is read directly and hashed without that transformation.

The composite negative fixtures reject mismatches in a retried action, interactions, the default preload, a World-chain utility and a World report. The batch rejects changed action and reconnect hashes. A separate oracle executes the actual zsh assignment and hashes its output using Node's OpenSSL-backed crypto, including synthetic trailing-newline and CRLF cases.

Tests, run via SEMIO_LANGUAGE=en PYTHONDONTWRITEBYTECODE=1 repo tools exec --light python -- <ticket>/<test>:

- test-composite-browser-oracle.py: passed; preload mismatch test failed before the fix.
- test-browser-serial-batch.py: passed; preload mismatch test failed before the fix.
- test-preload-provenance.py: passed.

These are isolated fixture tests, not a browser acceptance run. The shared Process ticket and generated outputs remain owned by the main task.

## Independent integration verification

The repository-managed shell guard initially failed because its isolated Preview fixture staged the serial-batch script without its new preload helper. The fixture now stages the helper with the script. Its stage admission, guarded terminal status and provided Preview reuse tests pass. The composite, serial-batch and zsh/Node digest checks also passed independently. Earlier mounted reports sampled during this check predate the preload-hash field. Actual V9 reports must supply and match that field.
