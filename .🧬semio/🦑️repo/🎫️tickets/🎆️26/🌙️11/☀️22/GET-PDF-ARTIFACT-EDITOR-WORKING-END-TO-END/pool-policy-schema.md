# Test File Pool Policy Schema

The pool runner reads the required concurrency, timer and environment variable settings from the test-file policy. Its schema forbade the existing `pool` property. The Policy schema now requires and validates this closed object, with positive concurrency and tick, nonnegative grace, timer limits, and named environment variables.

The ticket input `pool-policy-check.mjs` validates the live JSON with the independent Ajv Draft 7 validator. Before the schema change it failed on the unexpected `pool` property (run 20261213T105701776Z-82791-mbuupk). Afterward the policy passed and nine malformed pool variants were rejected (run 20261213T105729739Z-83574-k9zvnv). No canonical test-file execution or reseal was attempted.

Changed files: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧬️schema/🔣️.json`; ticket inputs `pool-policy-check.mjs` and this report.
