# Disk Cleanup on C: (2026-12-05)

## Outcome

No files were deleted. Free space on C: already exceeds the 80 GB target, so the cleanup was not run.

## Free space

| Measure | Value |
|---|---|
| Total (Get-Volume C:) | 842.2 GB (784.5 GiB) |
| Free, measured 18:45 local | 102.7 GB (95.7 GiB) |
| Free, reported by the request | ~16 GB of 785 GB |
| Target | > 80 GB free |

The request's figures do not match the drive as measured now. Either the 16 GB figure was taken earlier, or it refers to a different volume. Free space should be re-checked before deciding whether more cleanup is needed.

## Running processes checked

- bun.exe: replica, fleet, vite (ports 6086 to 6089), remote-execution sidecars, repo run-many for norm-din4108 and repo-mcp.
- cargo.exe (pid 23728): `--manifest-path C:/semio/???hub/Cargo.toml` with the GET-FEM-3D ticket profile. It does not reference `C:\semio\.cache\b\r\m\u\l\d`.
- No running process references any `C:\t` lane.

## Sizes of candidate paths (measured)

Stale means newest file older than 24 h (newest file is from 2026-12-04 or earlier, now 2026-12-05 18:47).

| Path | Size | Newest file | Status |
|---|---|---|---|
| C:\t\bulkchk | 34.01 GB | 2026-12-04 14:40 | Stale, not referenced, deletable |
| C:\q | 21.56 GB | 2026-11-27 | Stale, deletable |
| C:\z\p | 9.04 GB | 2026-11-27 | Stale, deletable |
| C:\v | 8.12 GB | 2026-11-25 | Stale, deletable |
| C:\semio\.cache\s | 2.35 GB | 2026-12-02 | Stale, deletable |
| C:\semio\.cache\fw2 | 2.87 GB | 2026-12-02 | Stale, deletable |
| C:\semio\.cache\fwr | 2.19 GB | 2026-12-02 | Stale, deletable |
| C:\t\reb | 1.30 GB | 2026-12-04 14:17 | Stale, deletable |
| C:\t\3db | 0.77 GB | 2026-12-03 | Stale, deletable |
| C:\b | 0.17 GB | 2026-11-23 | Stale, deletable |
| **Subtotal stale** | **~82.4 GB** | | Would bring free space to ~185 GB |
| C:\semio\.cache\scratch | 5.68 GB | 2026-12-05 10:14 | Recent, kept |
| C:\semio\.cache\f | 0.72 GB | 2026-12-05 18:45 | Active, kept |
| C:\semio\.cache\b\r\m\u\l\d | 0.00 GB | 2026-12-05 02:02 | Recent, kept |
| C:\t\femtmp, C:\t\pyx, C:\t\rs3tmp, C:\t\stall, C:\tmp, C:\ti, C:\txi, C:\dev | under 0.01 GB each | | Not worth deleting |

Protected lanes were not measured or touched: C:\t\wd, C:\t\wdb, C:\t\wdtmp, C:\t\fn2, C:\t\fn3, C:\t\desc.

Windows temp (C:\Users\Ueli\AppData\Local\Temp): 2.29 GB in total, 1.23 GB older than 3 days (9104 files). Not deleted.

Task output files under C:\Users\Ueli\AppData\Local\Temp\claude\...\tasks\*.output: the size measurement failed on a pattern error, so the size is unknown. Not deleted.

## Next step if more space is needed

Delete the stale list above in this order: C:\t\bulkchk, C:\q, C:\z\p, C:\v, then the smaller entries. Re-check the free-space figure first.
