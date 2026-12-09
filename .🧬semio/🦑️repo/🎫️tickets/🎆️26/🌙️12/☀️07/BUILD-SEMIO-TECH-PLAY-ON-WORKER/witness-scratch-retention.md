# Witness Scratch Retention

Graph witness strings had a process-private table under the operating-system temporary directory. SIGKILL bypassed its exit cleanup, leaving each table behind.

The table now creates a PID-stamped directory through the existing managed scratch primitive. The existing cache collector retains live PID owners and retires stale dead-owner directories. Once the table has opened its file, it tries to unlink that pathname and remove the empty directory; on platforms that permit unlinking an open file, kernel descriptor lifetime immediately reclaims the bytes on process death. When unlinking is refused, the open file remains in managed scratch and the existing collector can reclaim it after its owner exits.

The fixture-backed test failed against the previous unmanaged directory and passed after the change (`20261208T185506119Z-52616-tuyua7`). It compares IDs with the existing Python oracle, forces eviction from the table cache before rereading the open descriptor, and kills the producer. Managed Node 24 loaded the native module and read the table (`20261208T185417420Z-51200-h2e8t8`). Windows fallback follows the existing managed scratch contract but has not been exercised on a Windows host. Legacy temporary directories are handled by a separate checked cleanup.
