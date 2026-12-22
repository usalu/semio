# Older generated storage inventory

Read-only `lstat` inventory of ticket `🗑️generated`; allocated bytes use filesystem block counts. Candidate groups below are old logs for coordinator review, not a finding that they are unreferenced or unheld:

- `r0114`: 163,475,456 bytes allocated across 66 files, predominantly December 14 test and playground logs.
- `r0115`: 41,373,696 bytes allocated across 36 files, predominantly December 15 logs and JSONL.
- `stdio-plugin`: 28,876,800 bytes allocated, mainly December 14 check logs. It also contains small input scripts that must be retained.
- Top-level `check-0.log` through `check-10.log`: 111,595,520 bytes allocated, all December 14.

No individually observed generated file above 50 MiB was an obviously obsolete binary or duplicate capture. The 188,010,496-byte ad07 log is recent evidence and excluded. The 145,133,568-byte `gocache` has files modified on December 21 and may be active; `p` is the Python oracle environment and `prerequisites-custody-LU4pBk` holds prerequisite custody. All are excluded. The above old log groups together are substantially smaller than the reported 2,525,840,999-byte shortfall. No holder check, deletion or cleanup was performed.
