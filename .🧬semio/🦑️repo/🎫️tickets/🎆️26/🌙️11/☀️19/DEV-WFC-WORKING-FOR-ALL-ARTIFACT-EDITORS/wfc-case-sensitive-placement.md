# Case-sensitive placement audit

The directory backend tests case sensitivity by creating two case-distinct names in its scratch directory and tests directory exchange separately; on macOS it uses the native exchange port. No bypass or fold-safe mode is declared for macOS. These are mutating probes and were not run in this audit.

The existing /Users/ueli/.lv mount is a distinct device, but its root is uid 0 mode 0755 and not writable by the current user; its only child .fseventsd is also root-owned and not writable. Its existing .fseventsd and .FSEVENTSD names resolve to the same inode, indicating case-insensitive behavior. The authored overlay policy creates APFS, not APFSX. It is not a suitable state root as observed.

/Volumes/semio-store is a candidate: its root is owned and writable by uid 501; a pre-existing filename's upper-case spelling does not resolve, consistent with case sensitivity, and statfs shows approximately 52 GB free. Its mount type, atomic exchange behavior, machine-local custody and capacity requirements were not established; no write, probe or mount was performed. Existing case-sensitive mounted cache volumes are already owned by active partitions, not available as independent machine roots.
