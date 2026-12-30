# App-channel release linkage

The TypeScript package entry `🧰️framework/📦️packages/🟦️typescript/🧾️app-channel/🟦️.ts` re-exports `DocumentArchiveCustodyUncertainError` from the app-channel module, but that module does not export the symbol and the archive-transfer implementation does not define it. The package entry therefore fails at runtime when loaded.

The remaining references are tests: `archive-transfer/🧪️tests/admitted-uncertain.test.ts` expects the error and `ArchiveTransfer.finishAdmitted`, and the OS folder-archive and app-channel-client tests expect `AppChannelClient.finishAdmittedDocumentArchiveLoad`. Neither method exists in the current implementations. The current archive-load host accepts numeric operation IDs while these tests require exact bigint IDs. The current OS channel adapter has no `loadAppFolderArchive` implementation. This indicates a wider partially missing contract; adding an isolated error class would not implement the custody semantics.

Removed the stale re-export; no production consumer exists. The package-entry regression failed before the change with the exact missing-export SyntaxError and passed after it via `repo test-file`. The archive-ingress tests remain untouched.

A complete folder-ingress restoration must define the exact u64 representation in the wire contract and codec, implement guest-admitted polling, cancellation, terminal acknowledgement and uncertain custody, expose it through the app-channel facade, and connect the OS folder adapter. Its existing schema fixtures and tests capture these expectations. This is separate from making the package entry load.
