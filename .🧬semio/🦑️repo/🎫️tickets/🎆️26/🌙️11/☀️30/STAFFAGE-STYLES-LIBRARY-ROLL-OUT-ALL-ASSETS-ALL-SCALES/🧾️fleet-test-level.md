# Fleet Test Level During Staffage Verification

The first remote style-scales run was killed at the 15-second fundamental budget even though the invocation requested `SEMIO_TEST_LEVEL=long`. A local retry with `SEMIO_TEST_FILE_OFFLOAD=never` used the 900-second long budget and passed all 24 cases.

The checkout-test client forwarded only the service origin. The remote worker already applies the forwarded environment after schema validation, so the checkout-test policy now forwards `SEMIO_TEST_LEVEL` too. The request schema accepts only the runner’s four levels and still rejects other environment keys.

The focused wire test failed before the schema change. It now passes with the repository validator, Ajv, and the worker’s serialized-request path. The shared vectors exercise all four valid values and an invalid one. Six focused tests passed, including the existing closed-schema tests. The full checkout-test suite subsequently passed all 33 tests via `repo test-file`.

The policy, schema, and test changes are under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test`. The fleet smoke run requested the long tier, then fell back locally because no compatible idle worker was available. All 24 style-scales cases passed again. Live-worker verification remains pending.
