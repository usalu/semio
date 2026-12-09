# Native Namespace Refactor Blocker

Two current dependency-sync attempts failed while loading Native storage because `💾️storage/🟦️.ts` reads the removed `schema.definitions.NamespaceProtocol.const`. This is not a single dangling reference: the same owner imports `NativeStorageNamespaceIdentityV1` and `NativeStorageNamespaceReceiptV1`, reads `allocation.namespace`, and calls `admit("NamespaceReceipt", ...)`, while the current journal model and schema no longer define those types, fields or definitions. No canonical relocation was found under Native storage.

Removing the first failing lookup would expose the remaining incompatible custody paths. No source was changed in this read-only investigation; the ongoing namespace refactor needs to settle before dependency sync or a new graph invocation can be verified.
