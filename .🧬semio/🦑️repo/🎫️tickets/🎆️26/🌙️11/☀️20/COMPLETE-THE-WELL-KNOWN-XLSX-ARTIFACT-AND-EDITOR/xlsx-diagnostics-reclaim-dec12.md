# XLSX diagnostic archive and disk recheck

Free space briefly fell to 124,628,992 bytes. It had recovered to 895,397,888 bytes before cleanup started. Cleanup selected only old regular log files immediately inside this ticket's generated directory and skipped any live open files, symlinks, and multiply linked or foreign-owned files.

All 74 members were independently rehashed from the completed archive, and each eligible original was rechecked after a fresh open-file inventory before its raw copy was removed. The archive retains byte payloads and modification timestamps. It occupies 49,226,801 bytes and has SHA-256 35c16fec17c60b5d4a8e03580f2e2d5ab92b73fd5f61cf20ec05bdefaedb7ccd. No source, active run input, replica state or other ticket was removed.

The 74 raw copies occupied 682,455,040 allocated bytes. The measured free-space increase was 633,384,960 bytes, leaving 1,528,782,848 bytes free when cleanup finished. The native compiler's 8 GiB admission remains unmet.

See [the verified archive](🗑️generated/xlsx-diagnostics-reclaim-dec12.tar.gz), [member hashes](🗑️generated/xlsx-diagnostics-reclaim-dec12.tar.gz.json) and [raw-copy removal receipt](🗑️generated/xlsx-diagnostics-reclaim-dec12-removed.json).
