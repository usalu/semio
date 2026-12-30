# WFC grid3d rule mutation ownership

Create, delete and change rule form a mutually related rule mutation family: create and delete construct each other's inverses, and change constructs its own inverse. Their new crate depends on the existing snapshot and exposes the same modules through the original mutation aggregate, keeping the cell constraints on the other side of the dependency edge. No source-limit policy changed.

The schema fixture and Bun/SQLite source-boundary comparison passed in run 20261229T183148905Z-8906-mdncxn: the aggregate is 74,646 bytes / 31 files / 1,411 active lines and the rule owner is 15,484 bytes / 10 files / 320 lines, each against 262,144 bytes / 32 files / 4,000 lines. Manifest path dependencies were checked to exist. Shared locks, Rust compilation and mutation-law tests are pending coordinated execution.
