# Resident Compiler Growth

The resident root commands `dev playground` and `dev hub` now request retained capacity, which supplies the authenticated rebuild scope required by compiler growth. Admission remains in the background. Other resident commands retain their existing policy.

The root retains its script-sized reservation for its lifetime, including idle periods, instead of accounting only observed memory; growth temporarily books supplemental capacity and pins the authenticated parent until released. The grant is retired when the root body ends. A valid sufficiently large inherited retained grant is reused; an unsuitable inherited grant is replaced. Existing running processes retain their original grants until restarted.

Focused live-tree commands:

```sh
SEMIO_LANGUAGE=en repo tools exec --light bun -- test './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🚪️root-command/🟦️.ts' './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🧪️tests/🟦️.ts'
SEMIO_LANGUAGE=en SEMIO_TEST_PYTHON_BINARY='/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14' repo tools exec --light bun -- test './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🧪️tests/🟦️.ts'
```

The first command passed all 14 root-command tests, including growth, missing-plan refusal, and release for both commands, but could not initialize the resident-server suite without the Python binding. The second passed all six resident-server tests, including schema validation, its Python oracle, and the background-handshake check. The duplicate managed `repo test-file` invocation was stopped during source snapshot preparation. Existing dev processes were not restarted.

Fresh combined verification with the pinned Python binding passed both current files in a single invocation. Bun reported 20 passing tests and 118 expectations. The active playground still predates this patch. The new Hub run explicitly requests a retained 1,536 MB command grant.
