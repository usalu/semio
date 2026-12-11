# Live Log Payload Source — 2026-12-10

DbStorage payload dispatch uses LogStorage, not the SQLite-named facade. LogStorage now implements the typed source open, read and close tasks with 32 retained Event Log source slots, generation and backend checks, bounded pages, release-signal reclamation and backend-close retirement. Its public PayloadStorage open method calls the shared DB I/O driver. A stale record or compaction requires abort and re-admission; this is not a pin surviving compaction. Event Log lock acquisition currently uses Control::NONE and cannot be interrupted while blocked.

An authored async regression traverses the actual LogStorage frontend and driver, matches three neutral page vectors and rejects delete plus same-byte replacement. An independent Node SQLite query matched all three page vectors. Rust tests were not run here; builds are queued separately by the coordinating agent.

Files: LogStorage module imports, schema and connection, executor, task executor, backend facade, unit test and source-page fixture.
