# Retired Dashboard Builds

Seven superseded standalone binaries in the ticket were archived, recovering 190,078,976 allocated bytes. Each original was checked for open files and active command references, pinned to its SHA-256 and filesystem identity, then checked again before removing the uncompressed copy. Restoring to a private file reproduced the exact bytes, file size and executable mode. The system gzip checker also validated all seven archives.

The current standalone, the two active matched-comparison executables and the Linux kernel, boot image and probe remain at their original paths. The [compression receipt](🗑️generated/dashboard-compression.jsonl) records each archive, original path, SHA-256, executable mode and allocated bytes recovered.
