# Replica Pack Removal Repair

Packgate and consolidation share one removal helper. On Windows access errors it checks that the path is a regular file, opens it, verifies that the handle identifies the same regular file, and changes permissions through the handle before retrying removal. Directories and symlinks never enter permission recovery. Other errors retain their original failure. This defect is not evidence that the audited framework directory modes were caused by pack cleanup.

An isolated Node fixture executed the actual helper with simulated Windows EPERM: directory and symlink modes remained unchanged, and a regular read-only file was retried and removed. The repository test-file runner did not return and was cancelled; Bun was unavailable locally. The added Bun test covers a directory, symlink, regular file, and absent file. Windows execution and a third-party comparison remain unverified.
