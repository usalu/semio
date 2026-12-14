# Tree Row Reuse Restoration — December 13

The live Interpreter tree imported a nonexistent row-reuse owner. Its actual walk builds DOM-keyed rows using ordered dependency identities, emits open-state and selection maps during traversal, and caches pick callbacks that close over the walk. The restored schema-owned row cache compares scope and row dependencies with `Object.is`, creates fresh lookup maps per walk, refuses to retain ambiguous duplicate keys, and prunes unseen entries only after a completed walk. A throwing or interrupted walk does not perform that pruning. The existing TreeWalkContext now declares its actual reuse owner type.

A row with a tree-level pick callback includes its exact walk in reuse dependencies. Without this, retaining its callback across a fresh map would dispatch a range against the previous snapshot. Other rows can still reuse their value; the selection optimization deliberately favors correct per-walk ownership for pickable rows. The synchronous walk itself has no asynchronous cancellation protocol.

The language-neutral fixture and schema are validated by Ajv, and an independent SQLite table models unique-key reuse, changed dependencies, removal, duplicates and scope changes. Additional tests cover fresh maps, `Object.is` including NaN and signed zero, and interrupted walks. The test was red on the missing source and now passes 3/3 with 37 assertions (`20261213T022754963Z-21365-cx8unm`); `repo limits` passed for all three production files. This is not a mounted React acceptance or full TypeScript build.

The former ShellHost outcome test now gets past the missing module but exposes a separate existing `TreeNestedProvider` missing export in the UI Tree row-alignment module; that behavior was not changed here.
