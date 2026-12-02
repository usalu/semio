# Cut7 Scoped Disk Audit

Read-only inspection of ticket `🗑️generated`, no deletion. The large trees `native-tests` (52 GiB) and `native` (18 GiB) are the future native and active WASI build caches; no reclamation recommended within either. `modwork` (668 MiB) carries publication material and is also excluded. Sizes from `du` are apparent allocation summaries at inspection and may change.

Two exact duplicate finished log copies are candidates while their canonical counterparts and receipts remain:

| Candidate | Bytes | mtime local | Links | Exact retained copy SHA-256 |
| --- | ---: | --- | ---: | --- |
| `🗑️generated/oe-fin1-out-1.txt` | 13,782,680 | 2026-12-01 05:04:11 | 1 | `oe-fin1-out.txt`, `248cbafb876e027fa8373bf03fce85f24c35a45b8d8cbb0b88f4d59ed31aa06e` |
| `🗑️generated/oe-fin2-out-1.txt` | 4,154,812 | 2026-12-01 06:23:03 | 1 | `oe-fin2-out.txt`, `03bf0cac54895e4ae75d31197c98f6df5b7e303187fb230c5b51fefd7efd2b72` |

Both `.done` receipts say `exit 0`; `framework-laws-green.md` cites the retained canonical files. `lsof` returned no open handles on either candidate at inspection. Combined 17,937,492 bytes (~17.1 MiB); this is negligible versus 13 GiB remaining. A third duplicate `robotic-build-attempt-1.txt` (9,985,015 bytes; SHA-256 `8442f3bdcb4655db8192d2823cee2a1cf91d519a643153f6707d5fa56e6fb41a1`) equals `robotic-build.txt`, links 1, no open handle at inspection, but was excluded because robotic/cut7 publication is active or imminent. Other large outputs have not been established redundant; preserve them as evidence. Recheck hashes and open handles immediately before any removal because the worktree is shared.
