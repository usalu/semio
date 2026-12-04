# Current Process TypeScript package verification

Recorded 2026-12-04 08:10 CET.

All four Bun test files invoked by the authored Process package test passed directly through the repository tool runner. The 11 tests and 35 assertions cover the authored browser contribution, four machine catalogs, the editor and extension closure, bridge and Hub inventory, document genesis, and both demo assets. The package command’s retained-route audit passed separately using its same exported implementation. It verified 34 migrated routes, comprising 27 bounded, one file-import and six resumable routes, and rejected its built-in negative cases.

The direct checks exercised the test and audit bodies against the checkout. The managed `repo run @semio-tech/process-js:test` invocation still needs to finish its declared composition generation and graph-managed run. It started separately in session 26498 with strict source capture. The existing eight-path strict typecheck has a different scope and stays under its existing owner.

The paired Robotic WASI build has been admitted and is producing compiler output on V9. The publication identities and browsers remain pending.
