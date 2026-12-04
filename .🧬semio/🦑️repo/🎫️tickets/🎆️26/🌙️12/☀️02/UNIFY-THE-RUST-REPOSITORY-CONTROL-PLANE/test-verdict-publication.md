# Concurrent test verdicts

The test-file command previously wrote through a predictable sibling. A single run overwrote and removed an existing file at that name. Concurrent test runs could also overwrite each other's unpublished verdicts. The command now publishes through the existing atomic text writer, which uses independent temporary siblings and cleans up failed writes.

The regression reproduced before the change. Six independent Bun processes then published sixty 256 KiB JSON verdicts to one destination, exited successfully, left one intact final value, preserved the existing neighboring file, and left no temporary siblings. The existing command-level regression also checks the neighbor after a failed test verdict. [Process verification](verify-verdict-publication.mjs)
