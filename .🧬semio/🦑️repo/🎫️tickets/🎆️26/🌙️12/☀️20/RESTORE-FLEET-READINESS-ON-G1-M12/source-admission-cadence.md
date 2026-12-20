# Source Admission Cadence

The retained m03 progress policy included sourceAdmission.minimumPublicationMilliseconds of 250, but the live policy lacked it while the writer still read it. Before repair the extracted actual writer and an independent SQLite decision both emitted checkpoints 1 and 4 instead of the expected 1, 3 and 4.

Restored the 250 ms value, added a schema-defined language-agnostic fixture and a regression scenario. The extracted writer now agrees with SQLite and the fixture; Ajv validates the fixture and TypeScript reports no parse diagnostics. The complete repository test suite and a fresh readiness run have not completed, so blocker g1-m12-1079 remains open pending those checks.
