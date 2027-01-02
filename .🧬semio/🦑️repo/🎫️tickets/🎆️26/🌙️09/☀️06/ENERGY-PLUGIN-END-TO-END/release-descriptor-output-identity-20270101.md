# Component descriptor gate for exact output removal

The official Energy static-site exporter and Pages stager now check the active editor action signature after matching the source and published descriptor bytes. Exactly one RemoveOutputVariable action must declare required, nonnullable string inputs for name, key and reporting frequency. The reporting frequency must carry the five authored native options. A pair-only earlier descriptor cannot pass merely because its JSON and Pack copies match.

The test uses byte-identical copies for the good descriptor and each negative case. Ajv independently refused missing, optional, nullable, incomplete and duplicate cadence inputs. The earlier exporter incorrectly accepted a pair-only case in `20270101T120307952Z-16247-1s0cva`. The updated static-site suite passed 27 tests and 162 assertions in `20270101T120347288Z-16906-g3h844`, and isolated receipt v36 staging passed in `20270101T120347290Z-16907-hg3kue`.

The checked-in old descriptor is still pending regeneration by the component owner. No candidate or installed checkout was published. [Reporting identity source](output-frequency-integration-20270101.md) · [Release steps](current-release-run-order.md)
