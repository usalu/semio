# Emitter contention fixture

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🥾️prerequisite/🧪️tests/🟦️.ts` imports `./contention.json`, which is absent. A bounded search of the plugin subtree found no file named for contention and no JSON containing its `peerPublishes` field. Authenticated reads of g1-m01, g1-m02, g1-m11, g1-m20 and g1-server also reported the exact fixture absent. The m11 and m20 test callers matched each other, but neither supplied the fixture.

No canonical moved fixture or exact authored bytes were established. The test reference was not changed and no replacement was invented. The test's contention and SQLite oracle cases cannot load until their actual fixture is recovered or deliberately authored and validated as a separate task.

## Authored replacement

On explicit instruction, a new two-case fixture was authored for peer publication and no peer publication, with a schema requiring both states. The test imports it from the fixture taxonomy, validates the schema with Ajv, and retains both its actual contention check and independent SQLite oracle. The missing-fixture red run was `20261227T151822595Z-51444-t5idnx`; the full prerequisite test file passed 22 tests and 145 assertions in `20261227T151906530Z-53031-vcf72r`. These are newly authored cases, not recovered historical bytes.
