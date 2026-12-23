# The generated plugin catalogue is empty (23 Dec 2026)

- `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json` is `[]`; `🩺️diagnostics.json` lists 75 components, all `stale-channel`: their descriptors were built for channel 25, the host is at channel 26.
- It affects every plugin, not only Flow. No component loads from the catalogue until its descriptor is rebuilt.
- Order: Rust green (core, plugin, extensions), then `repo run workspace:components -- describe <name> --profile prototype` for `flow` and the nine `flow-extension-*`, then regenerate the catalogue, then the on-demand activation suite (21 pass, 1 fails on the empty catalogue).
