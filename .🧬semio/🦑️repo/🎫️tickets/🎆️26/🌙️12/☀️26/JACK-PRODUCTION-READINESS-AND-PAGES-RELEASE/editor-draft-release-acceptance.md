# Full-editor draft recovery acceptance

The historical, unmodified Chromium harness ran the graph mutation Undo and Redo scenario and both unsaved editor draft choices against exact site 605681ad7aeaa06e. Run 20261229T163626991Z-21227-3fjses passed graph Undo and Redo in 16 seconds and draft Restore and Discard in 31 seconds. Its report SHA-256 is fcb466bf7d9dd77489b6b40157220a13839edfcc81e0abbd6fb29c8fdd5792d2.

In a separate clean Chromium context, run 20261229T163727225Z-23741-eimc4b used the authored harness to terminate the test worker during replay. It passed, observed the next start usable in 3.4 seconds, restored the exact draft, and ran the restored query. The full scenario took 34 seconds and its report SHA-256 is 3004f389efede470670e0b5adf2595bcac2583cfb731a3d3a36f4fe996d0f139. These are local observations on the prior site, not a general recovery timing guarantee.

The mounted editor promotion gate now selects both draft scenarios in the existing CPU suite and still requires the exact passing scenario set. Repo run 20261229T163925742Z-28634-s6b9n6 passed six focused report, touch and promotion tests with 51 Bun assertions, including the neutral missing-crash case and an independent SQLite check. Run 20261229T163925752Z-28635-9bn7ce independently applied the same exact scenario reader to both real reports. The site inventory reverified afterward as all 191 files and 72,879,666 bytes in 20261229T163925741Z-28633-h6d9p6.

These scenarios cover editor draft persistence and recovery, not importing a changed document archive or replaying committed graph operations from that archive. The fresh source-bound candidate still needs its own report for every mounted scenario.
