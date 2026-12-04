# Snapshot Restart and Backup Custody

The exact public `repo run @semio-tech/repo-client:dev -- --version` reached three source-manifest restarts after real Cargo and Nx preparation. The final restart exited 1 after 1 hour 45 minutes 49 seconds, with empty stdout. Bun named the missing `SNAPSHOT_OWN_BACKUP_SUFFIX_V1` export from the snapshot module. The frozen writer imported that name but the export and companion lane-pruning changes were absent from the shared file.

The snapshot module now publishes the existing `.frozen` suffix, reserves that suffix case-insensitively when taking lane names, and excludes backup directories from the lane count. Pruning removes a retired lane's sidecar under its lease unless the path has independent lane ownership or snapshot metadata. The frozen writer and pruner use the same suffix.

All seven lane tests passed with 49 assertions. The neutral fixtures use Ajv and SQLite to check when age or capacity may prune a lane. They cover held backups, a retired lane's backup, and the case where a similarly named directory carries independent snapshot metadata. In the earlier combined run, 31 of 32 tests passed. The compiler delegation test exceeded its timer while waiting for an ordinary capacity reservation. A separate admitted retry is pending.

The exact public command was reissued with profiling and no argument changes. Run `20261203T184452118Z-42527-idtirg` passed the repaired snapshot import, captured 181,021 files, and reached ordinary graph admission. Terminal version output was pending at the time of this note.

The repaired public attempt subsequently verified and sealed its graph and immediately grew its existing reservation for four jobs. Its first captured execution refused the Source reader's own image when the process born at 19:44 CET used a loader predating the immutable image-reader change at 20:01 CET. The current loader passed two real process laws for pinned bytes and top-level own-image reads. Only the exact obsolete client Original was stopped, under its ordinary SIGINT gate with exit 130. The identical public command was reissued with the current loader and no Source fallback.
