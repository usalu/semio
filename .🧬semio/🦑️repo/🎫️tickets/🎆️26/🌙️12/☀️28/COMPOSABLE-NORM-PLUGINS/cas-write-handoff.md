# CAS write handoff

The remote cache imported `requireCasWholeV1` and called the handle-based `writeCasChunkV1`, while the local writer exported only a callback-based writer. The g1-server read receipt `20261229T153339845Z-69071-a4yuvg` supplied the writer (SHA-256 `0e104bef9bc5a99f4e6d1bb8059a36b4f6bfedda2156b415703e400289db26a9`); its exact bytes were restored. Receipt `20261229T153524885Z-71691-usajc5` supplied the matching shared language-neutral vectors (SHA-256 `6f9da82126c9f8ebaa18e41c81e2d2826e33c71dae54af8234ef2b14e13010aa`).

The local CAS store now uses the handle interface for ingest and unpack, checks the staged size before publication and after adoption, and propagates write failures while retaining its local root and packing protections. The SQLite oracle test uses the shared vectors. A repository-wide search found no other callers of either writer function.

Focused receipt `20261229T153622044Z-73221-ln4cqq` reports 11 passing tests and 50 assertions across the Python and SQLite oracle tests, CAS ingest and unpack, and remote-cache import and writes. `repo limits --strict --json 🌎️hub/Cargo.lock 🌎️hub/Cargo.toml` returned exit 0 with no limit rows; no further missing import appeared in that invocation.
