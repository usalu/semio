# Pages transaction locator and recovery

The installer now checks the public transaction locator against the same path limit as the lock, checkout, staging and backup entries. The old shared assertion accepted a checkout whose lock fit at 256 units while its locator exceeded that boundary. The neutral case reproduces the mismatch without creating an overlength filesystem path.

Two publisher tests also still hand-built obsolete transaction names. They now use the installer layout for the actual pending journal, saved payload and path accounting. The partial rollback fixture again exercises recovery after the earlier rollback restored the entry page. All 25 publisher tests pass with 260 assertions. Tests executed in a ticket-owned scratch root.

The shared fixture schema and independent SQLite UTF-16 oracle cover the locator vector. The combined publisher and physical same-volume path suite passed 28 tests and 286 assertions. For the existing runnable checkout 26e071997946c958, Git reports zero ignored files across all 277 declared inventory and CNAME paths. That local check does not attest the repository’s hosted build configuration.
