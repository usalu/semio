# Ticket disk reclaim candidates

Read-only inspection at 2026-12-12 08:08–08:09 UTC. The supplied host sample of 6,866,345,984 bytes against an 8,589,934,592-byte floor has a 1,723,588,608-byte gap; actual free space and admission change over time. No files or processes were changed.

The ticket’s own `🗑️generated` tree measured 3,487,608,832 allocated bytes by `st_blocks × 512`, including 453 root `.log` files totaling 3,350,110,208 allocated bytes. A bounded tail scan found 277 root logs last modified before 2026-12-12 00:00 UTC containing one of `test result:`, `Cancelled (SIG`, `[xlsx-replay] exit`, `exit code`, or `ended with exit` in their final 8 KiB; these total 2,660,298,752 allocated bytes, above the supplied gap. This is a conservative terminal-marker classification, not a proof of exclusive ownership, open-file closure, successful results or physically reclaimable APFS blocks. The shared ticket may contain work or evidence of others. Examples:

| Relative log | Allocated bytes | Observed final outcome (UTC modification) |
| --- | ---: | --- |
| `browser-qualifying-cut.log` | 29,143,040 | SIGINT cancellation and lease-release text (Dec 10 20:32) |
| `browser-source-array-cut.log` | 27,746,304 | SIGTERM cancellation, replay exit 143 (Dec 10 21:59) |
| `browser-revision-frontier-cut.log` | 25,862,144 | replay exit 1 (Dec 10 23:39) |
| `mounted-archive-array-original-admission.log` | 24,518,656 | mounted test failed, 0 passed / 1 failed (Dec 10 08:52) |
| `mounted_xlsx_relationship_publication_reopens.log` | 24,334,336 | mounted test passed, 1 passed (Dec 10 06:06) |

The already preserved `retired-dec10-native-logs.tar.gz` contains four previous completed log originals named in `disk-swap-excursion-audit.md`; those historical raw candidates have already been handled by the parent and are not counted as present copies. Two current similarly named gzip pairs (`mounted-archive-array.log.gz` vs `.log`, `mounted-current.log.gz` vs `.log`) were streamed through SHA-256 and **do not match** their respective current raw files; they are not valid backup proof. No archive covering the 277 selected terminal logs, exclusive current task ownership, or full open-file census was established. Therefore no definitely abandoned, independently preserved 1.72 GB set is certified for deletion.

`repo fleet collect <worker> --what=ticket-output --dry-run` is an owner-verified class-level preview, but the documented interface has no selector for this ticket or exact paths; it is not an isolated operation for this request. `repo cache gc --area=…` similarly works on declared cache areas, not this specific ticket log list. Do not collect peered/shared caches or invoke a broader operation as a substitute. A safe next investigation is explicit per-file process/owner verification and a checksum-verified evidence archive of selected own outputs, followed by a scope-authorized retirement mechanism; no such action was performed.
