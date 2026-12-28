# Static-site part policy restoration

The live packer and route validator both import `📐️policy/🟦️.ts`, which was absent. The managed 5751 cut's packer explicitly set `PART_BYTES = 20 * 1024 * 1024` and accepted safe integer configurable part sizes from 1 through that ceiling. The restored shared pure policy takes its minimum and maximum from the existing `SplitFile` part-byte schema, whose maximum now records that established ceiling. No new limit was invented.

The portable boundary fixture and independent Ajv check first reproduced the missing module (`20261228T151215707Z-37903-hb93gk`), then passed 1 test / 27 assertions (`20261228T151239440Z-38993-k73vf7`). The requested canonical site publisher suite passed 44/44 with `SEMIO_TICKET_DIR` and `SEMIO_TEST_ARTIFACT_DIR` in this ticket's generated folder (`20261228T151311106Z-40663-iks5k1`).

The direct pack suite initially passed 17/18; its gzip metadata test hit the pre-existing 256-character path guard because its test temp prefix plus ticket path was too long (`20261228T151351515Z-42322-rkd80i`). Shortening that test's own `packed-gzip-scan-` prefix to `g-` changed no production limit or assertion. The complete suite then passed 18/18 and 97 assertions with TMPDIR and the test artifact directories in this ticket (`20261228T151514249Z-46683-hy3g77`), including custom small split sizes. No Pages checkout was touched.
