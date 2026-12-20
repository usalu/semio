# Independent Local Conflict Backup Verification

Read 790 conflict rows and independently rehashed 761 distinct indexed local copies (38263280 bytes); 0 were missing, unreadable, mismatched, or had inconsistent manifests. This checks the recorded copy set at this instant, not future conflicts or semantic reconciliation. The local recovery guard must continue to protect these directories.

After the backup handoff, the current conflict listing contained 790 rows and 761 distinct retrievable digests; 0 were not in the verified backup index. Unindexed digests: []. This is a point-in-time comparison.

The backup process completed with exit 0 after its 35-second guard handoff. The original guard reported 1,248 recovery directories held with zero failures. A separate macOS `proc_pidinfo` query found 1,251 open descriptors on each of guard PIDs 49365 and 54474, consistent with those directories plus standard descriptors; this count does not itself identify descriptor targets. The login guard has not been tested through reboot and does not protect the period before login.
