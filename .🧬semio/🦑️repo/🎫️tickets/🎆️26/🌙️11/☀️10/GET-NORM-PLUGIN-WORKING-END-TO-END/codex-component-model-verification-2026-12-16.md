# Component and Model Verification, 2026-12-16

The earlier EN 1990 test repair report records the expanded mutation coverage and physical replay grant as unverified. A focused `repo cargo` prototype test was submitted for `semio-s-artifact-norm-en1990-mutations` and `every_variant_registers_an_approved_semantic_descriptor`. At the capacity observation it had not reached compilation; the graph-plan request needed at least 2,326 MB while reported headroom was 496 MB, and the dependencies image was at hard pressure. The component describe initiated separately was also awaiting admission. No new compiler or test verdict is established here.

The current mutation round-trip test still skips `RemoveSeismic` and `RemoveAccidental`, although its `rich_base` now contains one row of each type and both inverse implementations reconstruct the removed row at its index. This is a coverage observation, not proof that the skipped paths pass. Run the entire mutation test suite after capacity permits, then investigate and remove those exclusions with an observed passing result.

The December 10 component comparison was historical: five prototype and release model semantic digests matched then. The December 13 source-gate audit found later live source drift, so those receipts do not prove the current source cut.

## Browser verification route

The mounted products image contained no `play/prototype/pages` or `play/release/pages` cohort. The held publication reader therefore has no local Play pages to reuse. The scoped development service was not listening on port 6033. `repo test-file --remote-only` for the Norm browser route suite returned `no-idle-machine` in run `20261216T122601330Z-54900-bpats5`; no tests ran. Fleet status showed zero ready or idle workers at that observation. Without a served origin, that suite runs its fixture, verdict and Python oracle contracts but skips the actual hosted routes.

The separate Play acceptance run `20261216T122616691Z-55230-6jxz9g` was waiting for a 2,304 MB local grant, behind the existing live-core Cargo request and MCP work. Its admission log later reported 3,138 MB spare but an earlier 3,232 MB Cargo request still had priority. No acceptance result is established by these observations.

## Descriptor drift and DIN fixture suite

The live ISO 16757 editor defines and routes both `exportIfcGeometry` and `exportStepGeometry`, with a Rust test asserting both definitions. Neither string occurs in the committed Norm component JSON or SEMIO descriptor under `🌎️hub/🧩️compositions/📕️norm/🧩️component`. The saved descriptor predates these commands. The supported describe producer is needed to emit a consistent model pair; editing one projection by hand would not prove it reflects the actual compiled component.

The independent DIN 18599 SQLite TypeScript fixture suite was submitted via `repo test-file` as run `20261216T122857549Z-59860-up4d7p`. It captured source snapshot `0938325eddbf` and waited over 207 seconds for its 512 MB test grant while acceptance was active. The request was cancelled before execution to avoid competing with acceptance during host swapping; there is no test verdict.

A later direct `repo tools exec bun` run reported by the coordinator passed all 64 DIN 18599 SQLite tests. The graphless Norm action-payload suite subsequently exposed the strict schema oracle's missing protobuf number annotations. The shared vendor vocabulary now declares field and enum number map meta-schemas, including the protobuf reserved field interval. The Norm action-payload and existing protobuf projection suites passed together: 14 tests, 81 assertions, run `20261216T124628135Z-86227-2nnaq7`. The existing projection tests independently reject malformed tag maps and invalid annotation values; strict validation remains enabled.
