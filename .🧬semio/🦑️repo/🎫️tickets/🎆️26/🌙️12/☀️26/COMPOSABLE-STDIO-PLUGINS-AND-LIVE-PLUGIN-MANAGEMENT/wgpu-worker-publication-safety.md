# WGPU JavaScript publication safety

The production frame-worker writer previously wrote both generated worker files before the carrier and marker checks. With a rendered worker containing an ambient credentials option, the actual writer rejected the call after it had already replaced both files. A separate failing fixture showed identical valid bytes were rewritten, changing both output timestamps.

The worker producer now validates the rendered frame-worker content before publishing either worker. The frame, plugin-store, browser boot and renderer boot writers use the repository's existing change-aware atomic file publication helper. This makes each served file replacement atomic and preserves its inode and modification time on an identical render. The worker validation tests use captured rendered candidates and cover refusal before either write. Filesystem failures between separate asset replacements are outside this fixture.

The producer fixture passed against the eight-case portable corpus and an independent SQLite oracle. The direct carrier scanner passed the same language-neutral corpus. The confirmed current closure still contains all four entries and no source or export drift. Chrome executed the exact declared frame-worker bundle and exercised the install, reload and unavailable-owner doors. The managed file publication remains in the capacity queue.
