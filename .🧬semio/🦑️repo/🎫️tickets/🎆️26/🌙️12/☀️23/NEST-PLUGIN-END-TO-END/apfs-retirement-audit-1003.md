# Managed retirement dry run 10:03 UTC

`repo cache gc --dry-run --area=retired --reclaim=2GiB --json` completed with `plans: []`, `removed: []`, `freedBytes: 0`, and `fleetStatePartial: true`. It identified no retired-root candidate in this observation; the partial fleet state limits the conclusion. `repo cache gc --help` says held, recent and pressure-pinned entries are protected, managed images are returned to their owners, and reclaim is a comparison rather than a physical-byte guarantee. No deletion was performed.

Prior storage recovery audit found no verified Nest-owned idle artifact sufficient for the emitter shortfall. No named artifact volume or snapshot was established both eligible for its owner retirement and sufficient to recover physical APFS blocks.
