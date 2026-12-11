# EN 1993 overview case routing

The verification catalogue is a passive reference table. `En1993Cases` supplies entries and evaluators, but `En1993Snapshot` contains no design-case rows, its diff has no case delta, and the mutation resolver has no design-case insert, remove or edit route. The EN 1993 inference does not read or evaluate stored case rows. A browser using an empty or demo collection would therefore advertise actions that cannot persist or affect the assessment.

A complete implementation needs schema and storage for case rows, case deltas and mutation payloads, editor command and property routing, inference and incremental dependencies, serialization and fixtures, plus end-to-end add/edit/remove and evaluation tests. EN 1992 provides the existing owned pattern. The passive table is retained until that complete path exists.

The catalogue unit test previously called `render` with three arguments after its API gained `TreeWindows`; it now supplies an unhosted window context, matching the EN 1992 test.

Verification: the focused `repo test-file` did not return after approximately 40 seconds and was stopped; no test result is claimed. A source-level Python assertion confirmed the render signature, the test argument, and the absence of a `cases` field in the snapshot.

A native syntax check was also attempted, but `rustfmt` is not installed on this host. The full workflow remains outstanding; no case browser or partially persisted schema was introduced.
