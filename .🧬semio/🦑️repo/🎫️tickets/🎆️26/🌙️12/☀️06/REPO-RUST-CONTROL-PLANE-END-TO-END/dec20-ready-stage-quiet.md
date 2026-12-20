# December 20 Ready Stage Quiet Policy

The test runner import failed before any test executed. The stage quiet module read `definitions.Policy.const` from its localized waiting-text schema, which declares only `WaitingText`. The timing owner is the existing source-in-flux schema and its `readySettleV1` function. Stage quiet now passes the stage’s digest timestamps to that function and formats the two waiting lines from the local schema.

The watcher follows the existing language-neutral transition fixture and independent Python model. First observations with neither a known success nor a digest transition have no stale timestamp. A successful digest clears the observation timestamps. When the previously observed digest is later confirmed as a success, a newer stale digest starts a new waiting window. The existing test drivers now read the timing schema from its owning module.

Managed run `20261220T025757855Z-61440-8ug4xq` reproduced the import exception. Run `20261220T025910789Z-63613-jssrrz` passed all 34 tests across the exact Rust test runner TypeScript suite, stage quiet replay and lifecycle checks, and source-in-flux checks. The suites use SQLite and Python oracles. Scoped whitespace checks passed in `20261220T025910749Z-63616-rxxi8f`. No Rust or Cargo build was started.
