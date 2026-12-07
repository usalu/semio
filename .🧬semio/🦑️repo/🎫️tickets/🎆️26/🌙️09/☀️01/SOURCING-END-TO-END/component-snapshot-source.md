# Component Snapshot Source

The managed component script resolves its manifest against the Original source root. The component closure selects its plan from the held or explicitly requested snapshot after owner preparation and capture as appropriate. The prototype runtime gate now checks the declared source before its live fast path. Snapshot target metadata is read from the same image, while artifact publication remains anchored to the original workspace. Explicit snapshot paths retain their existing managed-directory and hold checks, and scheduler broker checks remain in place. Prototype iterate uses local descriptor mode, which writes the emitted pair beside the staged deliverable rather than to authored descriptor files.

Focused pinned Bun regression: 17 tests and 175 assertions pass, including the actual prototype runtime gate with language-neutral cases and Ajv validation, and the existing independent TOML oracle for frozen planning. The authoritative managed component or iterate command and real broker/build execution were not run in this work.

## Managed iteration observation

The root `components iterate sourcing --snapshot-sources` invocation sealed source `92a2957bd7fedb7ed8a9aeece964b944c3bcbda955bc388878a1f2a58256461a` with 174,961 files. Python SHA-256 independently matched the sealed inventory, and the held Hub lock and command-ingress file matched live at that observation. Actual component and browser acceptance are still in progress.
