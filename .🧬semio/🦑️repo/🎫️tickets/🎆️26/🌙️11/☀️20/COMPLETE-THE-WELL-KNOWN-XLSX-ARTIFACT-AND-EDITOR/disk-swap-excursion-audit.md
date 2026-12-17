# Disk and swap excursion audit

The live test run `.cache/f/runs/20261212T063445912Z-57410-wsckr6/run.json` ended with exit 1 after the host warden terminated cargo PID 73723 under alarm `73723.7f8b824b`, reason `danger`, trigger `swap-ceiling`; observed 596 MiB of a 1024 MiB grant. Its output says cargo-test failed 143 after 393.7 seconds running, with 442 seconds capacity and 80 seconds scheduler wait; this is infrastructure termination, not a completed test verdict. Snapshot `sha256:3102ca2af568`.

Four old, ticket-owned generated log candidates have terminal failed-test summaries and last modification December 10, 2026 UTC. Names are relative to this ticket `🗑️generated`:

| File | Logical bytes | Allocated bytes | Last modification UTC |
| --- | ---: | ---: | --- |
| `mounted-archive-array-before-stage-name.log` | 110893524 | 110895104 | 07:41:39 |
| `mounted-archive-array-quoted-preflight.log` | 110842504 | 110845952 | 08:04:25 |
| `mounted-archive-array-preflight-localized.log` | 110842146 | 110845952 | 07:55:23 |
| `mounted-current-before-viewport-stream.log` | 110477584 | 110481408 | 07:12:54 |

Total 443055758 logical / 443068416 allocated bytes. Their content, terminal summaries, ticket location and age establish they are generated historical test output; those facts do **not** prove no current process holds them open or that any peer no longer needs them. Lease listing is not a complete open-file inventory. Thus they are candidates for later owner-verified cleanup, not certified inactive files. There is no evidence they alone solve the swap-ceiling event; deleting disk logs does not directly free memory. No files or processes were changed.
