# Release capacity observation

Release `20261228T022034362Z-12554-eebl4p` was running and unverified at observation. The run held a 640 MiB grant. Graph service PID 8002 was waiting for a 6553 MiB graph-plan grant; another agent's dependencies process was also waiting and marked progressing. There was no lease cycle.

One fresh capacity sample showed 4585 MiB available, a 3276 MiB floor, -2312 MiB headroom, three grants and two waiters. The warden later reported warning pressure and had independently cancelled an unadmitted 2301 MiB script. No other resource was proved disposable; waiting for active work and normal admission is the supported route identified.

The coordinator subsequently observed source run `20261228T022034362Z-12554-eebl4p` receive a shrunken 1390 MiB graph grant at the 140-second mark and enter backend preparation, with an expected 300-second phase. This observation does not establish a terminal result.

The advertised read-only `repo cache gc --dry-run --json` reported zero stale compiler lanes before failing on capacity ledger format 10 versus 11 and an unmounted, mismatched fixed image g. It attempted to attach that image, unsuccessfully. Disk cache collection would not directly resolve the graph's memory wait. No release, graph service, or other work was cancelled or duplicated.
