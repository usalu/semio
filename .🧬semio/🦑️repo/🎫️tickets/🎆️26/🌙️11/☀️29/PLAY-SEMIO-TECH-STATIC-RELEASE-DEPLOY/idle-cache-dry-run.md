# Idle Cache Collection Dry Run

The main cache command accepted `repo cache gc --idle --dry-run` and forwarded both flags into the idle collector. That branch passed an execution flag to dependency generation collection and always ran remote-worker retirement and lease-registry pruning. Image reclamation already recognized planning mode. I found the discrepancy by reading the command during the disk headroom audit. I did not run the old flag combination.

The idle command now passes its planning mode to dependency collection and image reclaim and calls retirement only in execution mode. It keeps existing execution order. The shared orchestration runs against injected ports in the regression. A neutral JSON fixture covers both modes, and an independent SQLite query generates the expected effect order. The new test failed before the orchestration existed and passed afterward with four assertions. I left the live frozen release lane on its existing source while it compiled Puzzle.

The repair does not make eligible disk space appear. Both scoped source and dependency collection previews selected zero entries. The source preview identified and kept the active frozen root.

The seven resource-independent idle collector tests passed with 19 assertions, including the neutral regression and the SQLite oracle. The command module passed a Bun parse check. The separate APFS integration case was filtered during the active release to avoid allocating its throwaway image.
