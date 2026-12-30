# Codebase overview verification

The web Codebase tab opens with a sortable worker table and a folder breakdown. A worker selection exposes recent edits, active projects, job counts, the last recorded job and links to filtered evidence. Use the activity filter to find active workers, recent edits, builds, queued jobs, dev servers, stale reports or missing reports. Selecting a folder drills down. Selecting a build status count opens its matching packages and inspectors.

The local preview included 23 workers and eight repository areas. The final complete scan checked all 5,840 projects and showed 100 up to date, 34 needing rebuild and 5,706 unverified. Of those, 5,565 lacked a matching successful build. Readings are retained during rescans. The fleet returned a partial response. A missing activity label is not evidence that a worker is idle. Build freshness is based on observed local inputs and dependencies. See [package freshness](package-freshness.md) for the limits of that comparison.

The 45 targeted Rust tests passed. Browser checks in verify-overview.cjs covered worker selection, report and activity filters, folder navigation, the package inspector, all three status filters and German phone width. verify-codebase.cjs passed authenticated schema, sorting, paging and inspector checks. codebase-pty.py passed for the terminal summary and other terminal views. The CLI shares the extended codebase response. The native phone views were unchanged.

The browser is open on the local overview. The running binary and timing records remain in the active preview directory.
