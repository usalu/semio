# DWG release root capacity

Run 20261227T112628819Z-20873-n6531s was stopped during descriptor source snapshot after the root reached 1868 MB on a 1024 MB reservation. The finite prior for the exact DWG React release command is 2304 MB: the observed value plus a 256 MB allowance, rounded up to the 256 MB policy step. The reservation stays deferred until generated stages complete. Other playground variants and the DWG prototype keep their existing prior. Completed runs may raise the prior through the existing learning policy; this change does not establish a bound on source snapshot allocation.

The language-independent fixture records the measurement and expected grant; SQLite independently calculates its rounded value. The focused test first failed with 1024 MB and passed after the policy change. The full resident-server suite checks the table schema and independent Python implementation.
