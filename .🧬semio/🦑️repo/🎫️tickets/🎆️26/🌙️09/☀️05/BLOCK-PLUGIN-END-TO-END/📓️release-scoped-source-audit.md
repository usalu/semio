# Release compile admission audit

Observed Block run `20261230T031458085Z-16429-e2p08y`: at its 258-second capacity message it was still waiting for a 512 MB command grant, short 2,605 MB, with four requests ahead. The reported running graph-plan held 5,359 MB; Puzzle describe 1,803 MB and the worker status service 1,024 MB also appeared. This is a point-in-time queue observation, not a prediction of admission or a recommendation to stop any owner.

Puzzle run `20261230T030206540Z-68593-8opn2b` had produced actual Cargo compiler-artifact messages. Its 768 MB grant caused individual units that could not fit beside the driver to run alone with the remaining grant. No completion was established by this sample.

The managed `repo run <project>:<target>` interface exposes release configuration and `source`/`snapshot` choices, and `repo units run --only` is limited to its listed languages (not Rust). I did not establish from inspected source or receipts that a per-component alternative captures a narrower current source while retaining the complete required freshness and lease guarantees. Do not equate a selected target, an existing snapshot, or a stale guest with such proof. Continue observing the existing managed runs; inspect the source-capture owner and exact release receipt contract before proposing a different route. No compiler was launched or stopped.
