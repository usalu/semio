# Cargo Receipt Reader

The receipt reader is implemented in ⚡️caching/📦️artifacts/🏗️native-build/📥️published/🔎️receipt/🟦️.ts. It only accepts published/<20 lowercase hex>/<prototype|release>, checks issued invocation/control and original storage reservation, holds the compiler store and shared artifact lease, validates every directory and its realpath inside the held backing root, and rechecks storage after the consumer. The helper for an already admitted store additionally requires the original or descendant control.

The eight language-neutral locator cases and a real-directory/symlink-refusal check passed in two Bun tests; third-party Zod independently agrees on the eight locator outcomes. The positive physical-path test and symlink rejection ran on macOS; Windows skips the symlink assertion only when the platform denies symlink creation. Producer/verifier integration and a full native build were not part of this subtask.
